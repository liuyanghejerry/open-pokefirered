use super::*;
const TRACE:&str=include_str!("../../../../../assets/recreation-battle-pp/drafts/shared-status-pp-next-001/actual-original-001/plain-1.csv");
#[test]
fn shared_native_pp_original_cmd_and_perish_pressure_all_12672_rows() {
    let mut seen=[0usize;2];
    for line in TRACE.lines().skip(1) {
        let n:Vec<u32>=line.split(',').map(|s|s.parse().unwrap()).collect();assert_eq!(n.len(),27);
        let kind=n[1]as usize;seen[kind]+=1;
        let count=n[2]as usize;let attacker=n[3]as usize;let target=n[4]as usize;
        let field=(0..count).map(|i|Battler{pressure:n[5]&(1<<i)!=0,side:(i&1)as u8}).collect::<Vec<_>>();
        let permanent=n[10]==0&&n[11]==0;let exec=if n[12]!=0{16}else{0};
        let (pp,write)=if kind==0 {
            let got=command(Request{battlers:&field,attacker,target,move_target:n[6]as u8,
                slot:n[14]as u8,pp:n[7]as u8,hit_marker:n[8],ignore_pressure:n[9]!=0,
                permanent,controller_exec:exec,not_first_strike:n[13]!=0});
            assert_eq!(got.marker,n[16],"case{} native marker clear",n[0]);
            assert_eq!(got.not_first_strike,u32::from(n[17]!=0)!=0,"case{} native protect flag",n[0]);
            assert_eq!(got.advanced,n[26]!=0,"case{} busy/PC",n[0]);
            if exec==0&&n[8]&(NO_PP|NO_ATTACK_STRING)==0&&n[7]>=5 {
                assert_eq!(u32::from(got.pressure_count),n[7]-n[15]-1,"case{} unsaturated original cost",n[0]);
            }
            (got.pp,got.write_party)
        }else{
            let got=perish_pressure(&field,attacker,n[14]<4,n[7]as u8,permanent);
            assert_eq!(n[16],n[8],"Perish pressure does not consume PP suppression flags");
            assert_eq!(n[17],n[13]);assert_eq!(n[26],0);
            if n[14]<4&&n[7]>=5 {assert_eq!(u32::from(got.pressure_count),n[7]-n[15]);}
            (got.pp,got.write_party)
        };
        assert_eq!(u32::from(pp),n[15],"case{} actual source PP",n[0]);
        assert_eq!(u32::from(write),n[19],"case{} permanent controller emission",n[0]);
        assert_eq!(n[22],n[19]);
        assert_eq!(n[18],if write{attacker as u32}else{9},"case{} active battler",n[0]);
        assert_eq!(n[23],exec|if write{1<<attacker}else{0},"case{} native controller busy bits",n[0]);
        if write {
            assert_eq!(n[20],u32::from(pp));assert_eq!(n[21],9+n[14],"nativePP1+slot request");
        }else{assert_eq!((n[20],n[21]),(999,999));}
    }
    assert_eq!(seen.iter().sum::<usize>(),12672);assert!(seen.iter().all(|&n|n>0));
}
