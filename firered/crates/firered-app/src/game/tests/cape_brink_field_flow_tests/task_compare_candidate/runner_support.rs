//! Test-only runner provisioning. No environment variable or existing binary
//! is required: rustc embeds the explicit C closure, and cc builds one isolated
//! executable shared by OnceLock. Compiler failures fail tests with evidence.
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

include!("runner_support/embedded_sources.rs");

pub(super) struct Oracle {
    pub(super) binary: PathBuf,
    pub(super) provenance: Value,
}

fn private_directory(purpose: &str) -> Result<PathBuf, String> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| format!("private directory clock: {e}"))?
        .as_nanos();
    for _ in 0..128 {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "firered-tutor-stream-{purpose}-{}-{nanos}-{id}",
            std::process::id()
        ));
        match std::fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => {
                return Err(format!(
                    "exclusive private directory {}: {e}",
                    path.display()
                ))
            }
        }
    }
    Err("exclusive private directory collisions exhausted".into())
}

fn write_json(path: &Path, value: &Value) -> Result<(), String> {
    std::fs::write(path, serde_json::to_vec_pretty(value).unwrap())
        .map_err(|e| format!("write evidence {}: {e}", path.display()))
}

fn executable_record(path: &Path) -> Result<Value, String> {
    let bytes =
        std::fs::read(path).map_err(|e| format!("read executable {}: {e}", path.display()))?;
    // Dependency-free diagnostic only, clearly not a cryptographic hash.
    // Root's explicit qualification/audit binds SHA256 outside the Rust test.
    let fingerprint = bytes.iter().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    });
    Ok(json!({"path":path,"bytes":bytes.len(),"fnv1a64_diagnostic":format!("{fingerprint:016x}")}))
}

fn default_compile() -> Result<Oracle, String> {
    let work = private_directory("compiler")?;
    let source_manifest: Vec<Value> = C_INPUTS
        .iter()
        .map(|(name, bytes, hash)| json!({"relative":name,"bytes":bytes.len(),"sha256":hash}))
        .collect();
    write_json(
        &work.join("embedded-source-manifest.json"),
        &json!({
        "inputs":source_manifest,"origin":"rustc include_bytes of delivered source closure",
        "source_closure":include_str!("../../../../../../../../assets/recreation-cape-brink/drafts/game-task-compare-next-004/source-closure.json")}),
    )?;
    for &(name, bytes, _) in C_INPUTS {
        let path = work.join(name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("create staged source parent {}: {e}", parent.display()))?;
        }
        std::fs::write(&path, bytes)
            .map_err(|e| format!("stage embedded source {}: {e}", path.display()))?;
    }
    let binary = work.join(if cfg!(windows) {
        "stream-plain.exe"
    } else {
        "stream-plain"
    });
    let args = [
        "-std=c11",
        "-I.",
        "-O1",
        "-g",
        "-Wall",
        "-Wextra",
        "-Wno-unused-function",
        "-Wno-unused-variable",
        "-Wno-unused-parameter",
        "stream.c",
        "-o",
    ];
    let mut command = Command::new("cc");
    command
        .current_dir(&work)
        .args(args)
        .arg(&binary)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut record = json!({"mode":"default_isolated_source_compile","cwd":work,
        "command":"cc","args":args,"output":binary,"actual_wait":false,
        "source_inputs":source_manifest,"scope":"plain compiler; sanitizer qualification remains independent"});
    let child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            record["spawn_error"] = json!(error.to_string());
            write_json(&work.join("compiler.json"), &record)?;
            return Err(format!(
                "cannot spawn required cc: {error}; evidence {}",
                work.display()
            ));
        }
    };
    record["pid"] = json!(child.id());
    let output = match child.wait_with_output() {
        Ok(output) => output,
        Err(error) => {
            record["wait_error"] = json!(error.to_string());
            write_json(&work.join("compiler.json"), &record)?;
            return Err(format!(
                "required cc wait failed: {error}; evidence {}",
                work.display()
            ));
        }
    };
    std::fs::write(work.join("compiler.stdout"), &output.stdout)
        .map_err(|e| format!("compiler stdout evidence: {e}"))?;
    std::fs::write(work.join("compiler.stderr"), &output.stderr)
        .map_err(|e| format!("compiler stderr evidence: {e}"))?;
    record["actual_wait"] = json!(true);
    record["actual_exit_code"] = json!(output.status.code());
    record["actual_status"] = json!(output.status.to_string());
    write_json(&work.join("compiler.json"), &record)?;
    if !output.status.success() {
        return Err(format!(
            "required cc failed ({}) with no skip/fallback; evidence {}",
            output.status,
            work.display()
        ));
    }
    record["executable"] = executable_record(&binary)?;
    write_json(&work.join("compiler.json"), &record)?;
    Ok(Oracle {
        binary,
        provenance: record,
    })
}

pub(super) fn selected_oracle() -> &'static Oracle {
    static ORACLE: OnceLock<Result<Oracle, String>> = OnceLock::new();
    let selected = ORACLE.get_or_init(|| {
        if let Some(path) = std::env::var_os("FIRERED_TUTOR_STREAM_ORACLE") {
            let binary = std::fs::canonicalize(&path)
                .map_err(|e| format!("explicit original-C oracle {}: {e}", PathBuf::from(path).display()))?;
            let executable = executable_record(&binary)?;
            Ok(Oracle { binary, provenance: json!({"mode":"explicit_root_qualified_override",
                "executable":executable,"qualification":"Root must bind the fresh qualified binary and SHA256 in its actual launch audit",
                "source_closure":include_str!("../../../../../../../../assets/recreation-cape-brink/drafts/game-task-compare-next-004/source-closure.json")}) })
        } else {
            default_compile()
        }
    });
    selected
        .as_ref()
        .unwrap_or_else(|e| panic!("original C runner provisioning failed: {e}"))
}

pub(super) fn audit_course(name: &str) -> PathBuf {
    static AUDIT: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    let root = AUDIT
        .get_or_init(|| {
            if let Some(path) = std::env::var_os("FIRERED_TUTOR_STREAM_AUDIT") {
                let path = PathBuf::from(path);
                if !path.exists() {
                    std::fs::create_dir(&path)
                        .map_err(|e| format!("explicit audit parent {}: {e}", path.display()))?;
                }
                if !path.is_dir() {
                    return Err(format!(
                        "explicit audit parent is not a directory: {}",
                        path.display()
                    ));
                }
                Ok(path)
            } else {
                private_directory("actual")
            }
        })
        .as_ref()
        .unwrap_or_else(|e| panic!("private original-C audit setup failed: {e}"));
    let directory = root.join(name);
    std::fs::create_dir(&directory).unwrap_or_else(|e| {
        panic!(
            "fresh course audit directory {} required; never overwrite evidence: {e}",
            directory.display()
        )
    });
    eprintln!(
        "original-C actual Game comparison audit: {}",
        directory.display()
    );
    directory
}
