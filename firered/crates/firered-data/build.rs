use std::{env,fs,path::PathBuf};
fn main(){
    let dir=PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../assets/editor/audio");
    println!("cargo:rerun-if-changed={}",dir.display());
    println!("cargo:rerun-if-changed={}",dir.with_extension("json").display());
    let mut files=Vec::new();
    if dir.exists(){for entry in fs::read_dir(&dir).expect("Studio audio directory"){
        let file=entry.unwrap().path();if file.extension().and_then(|s|s.to_str())==Some("wav"){files.push(file);}
    }}
    files.sort();let mut code=String::from("pub static FILES: &[(&str, &[u8])] = &[\n");
    for file in files{let name=file.file_stem().unwrap().to_str().unwrap();
        println!("cargo:rerun-if-changed={}",file.display());
        code.push_str(&format!("({name:?}, include_bytes!({:?})),\n",file.to_str().unwrap()));
    }
    code.push_str("];\n");fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("studio_audio_files.rs"),code).unwrap();
}
