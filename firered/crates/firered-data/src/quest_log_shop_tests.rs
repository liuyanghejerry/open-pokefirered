use super::*;
use std::{path::PathBuf,process::Command};
#[test]
fn shop_history_and_both_native_event_payloads_match_3136_original_c_snapshots() {
    let fixture=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/shop_history_native");
    assert!(Command::new("sha256sum").args(["-c","SHA256SUMS"]).current_dir(&fixture).output().unwrap().status.success());
    let out=std::env::temp_dir().join(format!("firered-shop-history-original-{}",std::process::id()));
    std::fs::create_dir_all(&out).unwrap();let exe=out.join("original");
    let compile=Command::new("cc").args(["-std=c99","-O0"]).arg(fixture.join("harness.c")).arg("-o").arg(&exe).output().unwrap();
    assert!(compile.status.success(),"{}",String::from_utf8_lossy(&compile.stderr));
    let run=Command::new(exe).output().unwrap();assert!(run.status.success());
    std::fs::write(out.join("snapshots.txt"),&run.stdout).unwrap();
    let stdout=String::from_utf8(run.stdout).unwrap();let mut rows=stdout.lines();
    for seed in 0u32..64 {
        let mut history=History::default();let mut rng=seed+17;
        for step in 0..=48 {
            if step!=0 {
                rng=rng.wrapping_mul(1664525).wrapping_add(1013904223);
                let kind=match seed%3 {0=>Kind::Buy,1=>Kind::Sell,_=>if (rng>>3)&1==0 {Kind::Buy}else{Kind::Sell}};
                history.record(kind,(1+rng%349) as u16,(1+((rng>>9)%99)) as u16,
                    [0,1,2,199,200,9999,65535][((rng>>17)%7) as usize]);
            }
            let mut expected=vec![seed,step];
            for e in history.entries() {expected.extend([e.total_money,u32::from(e.last_item),u32::from(e.quantity),seed,u32::from(e.multiple_transactions),u32::from(e.kind)]);}
            let events=history.events(seed as u8);expected.push(events.len() as u32);
            for (id,payload) in events {expected.push(u32::from(id));expected.extend(payload.map(u32::from));}
            let actual:Vec<u32>=rows.next().unwrap().split_whitespace().map(|n|n.parse().unwrap()).collect();
            assert_eq!(actual,expected,"original C seed={seed} step={step}");
        }
    }
    assert!(rows.next().is_none());
}
#[test]
fn shop_history_preserves_first_type_order_same_item_repeats_and_nominal_money() {
    let mut h=History::default();assert!(h.events(3).is_empty());
    h.record(Kind::Sell,13,2,300);let p=h.events(3);assert_eq!(p[0].0,38);assert_eq!(p[0].1[9],0);
    h.record(Kind::Buy,4,1,200);h.record(Kind::Sell,13,1,300);
    let p=h.events(3);assert_eq!(p.iter().map(|e|e.0).collect::<Vec<_>>(),[38,37]);
    assert_eq!(p[0].1[9],1);assert_eq!(p[1].1[9],1,"bought flag forced TRUE even for one transaction");
    assert_eq!(h.entries()[0].total_money,450,"nominal sale value, independent of capped wallet");
}
