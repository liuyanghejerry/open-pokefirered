//! Original C bitfields/controller replay. This test adapter supplies only the
//! SAME explicit VB/transfer-disable schedule as the C driver, not a timer.
use super::Control;
#[test]
fn original_hardware_fade_bitfields_and_vblank_register_retirement(){
    let mut course=u32::MAX;let mut fade=Control::default();let mut pending=0u32;let mut mode=0u8;
    let mut registers=[123u16,9];let mut dma=0u32;let mut color=0x1111u16;let mut result=0u8;let mut rows=0usize;
    const COEFFICIENTS:[[u8;2];9]=[[16,0],[0,16],[0,0],[16,16],[2,5],[5,2],[31,0],[0,31],[31,31]];
    const DELAYS:[u8;6]=[0,1,4,63,64,255];
    for line in include_str!("../../../../../assets/recreation-battle-pp/drafts/move-end-owner-next-004/hardware-fade-original-001/plain-0.csv").lines(){
        let v:Vec<u32>=line.split(',').map(|q|q.parse().unwrap()).collect();assert_eq!(v.len(),20);
        let c=v[0];let n=v[1];let phase=v[2];let vb=c%3;let reset=(c/3)%2;let delay=(c/6)%6;let coeff=c/36;
        if c!=course{
            assert_eq!(phase,0);course=c;let pair=COEFFICIENTS[coeff as usize];fade=Control::begin(0xff,DELAYS[delay as usize],pair[0],pair[1],reset as u8);
            pending=0;mode=2;registers=[123,9];dma=0;color=0x1111;result=0;
        }
        let mut disabled=false;
        match phase{
            0=>{},
            1=>{if pending!=0{result=255;}else{result=if mode==2{fade.update()}else{assert!(!fade.active);0};pending=u32::from(fade.blend_cnt);}},
            2=>{
                disabled=vb==1&&n%3==1;
                if !(vb==2&&n%3==1)&&!disabled{
                    color=0x1234;dma+=1;pending=0;
                    if mode==2&&fade.active{registers=fade.transfer_registers().unwrap();if !fade.active{mode=0;}}
                }
            },_=>panic!("unknown original phase"),
        }
        let actual=[c,n,phase,u32::from(result),u32::from(fade.blend_cnt),u32::from(fade.delay_counter),u32::from(fade.delay),u32::from(fade.y),u32::from(fade.target),u32::from(fade.active),u32::from(fade.decreasing),u32::from(fade.reset_registers),u32::from(fade.finishing),u32::from(mode),u32::from(pending),u32::from(disabled),u32::from(registers[0]),u32::from(registers[1]),dma,u32::from(color)];
        assert_eq!(actual.as_slice(),v.as_slice(),"original C row {rows}: {line}");rows+=1;
    }
    assert_eq!(rows,298480);assert_eq!(course+1,324);
}
