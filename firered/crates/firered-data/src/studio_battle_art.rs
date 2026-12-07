//! Pixel-editor metatile prefabs bound to native battle terrains.
use std::{collections::HashMap, sync::OnceLock};
use serde_json::Value;
use crate::battle_gen::BattleTerrainImage;

pub(crate) fn render_prefab(bundle: &Value, id: &str, width: usize, height: usize) -> Option<Vec<u8>> {
    let prefab=bundle["prefabs"].as_array()?.iter().find(|p|p["id"].as_str()==Some(id))?;
    if prefab["width"].as_u64()!=Some((width/16) as u64)||prefab["height"].as_u64()!=Some((height/16) as u64){return None}
    let cells=prefab["cells"].as_array()?;if cells.len()!=(width/16)*(height/16){return None}
    let metas=bundle["metatiles"].as_array()?;let tiles=bundle["tiles"].as_array()?;
    let mut palettes=vec![bundle["palette"].as_array()?];
    if let Some(extra)=bundle["extra_palettes"].as_array(){for p in extra{palettes.push(p.as_array()?);}}
    let mut out=vec![0;width*height*4];
    for (cell,id) in cells.iter().enumerate(){
        if id.is_null(){continue}
        let meta=metas.iter().find(|m|m["id"]==*id)?;
        let parts=meta["tiles"].as_array()?;if parts.len()!=8{return None}
        for (n,part) in parts.iter().enumerate(){
            if part.is_null(){continue}
            let tile=tiles.iter().find(|t|t["id"]==part["tile"])?;
            let palette=palettes.get(tile["palette_index"].as_u64().unwrap_or(0) as usize)?;
            let pixels=tile["pixels"].as_array()?;if pixels.len()!=64{return None}
            for y in 0..8{for x in 0..8{
                let sx=if part["flip_x"].as_bool().unwrap_or(false){7-x}else{x};
                let sy=if part["flip_y"].as_bool().unwrap_or(false){7-y}else{y};
                let ink=pixels[sy*8+sx].as_u64()? as usize;if ink==0{continue}
                let hex=palette.get(ink)?.as_str()?.strip_prefix('#')?;
                if hex.len()!=6||!hex.is_ascii(){return None}
                let dst=((cell/(width/16)*16+(n%4)/2*8+y)*width+cell%(width/16)*16+n%2*8+x)*4;
                for c in 0..3{out[dst+c]=u8::from_str_radix(&hex[c*2..c*2+2],16).ok()?;}
                out[dst+3]=255;
            }}
        }
    }
    Some(out)
}

fn render(bundle: &Value, id: &str) -> Option<Vec<u8>> {
    let out=render_prefab(bundle,id,240,160)?;
    // Battle backgrounds are opaque. Unpainted pixels cannot expose stale frames.
    if out.chunks_exact(4).any(|p|p[3]!=255){return None}
    Some(out)
}

fn decode(library:&Value)->HashMap<String,BattleTerrainImage>{
    let mut result=HashMap::new();
    for bundle in library["tilesets"].as_array().into_iter().flatten(){
        let Some(bindings)=bundle["battle_backgrounds"].as_object() else{continue};
        for (name,key) in bindings{
            let Some(&(native_name, w, h, _)) = crate::packed_rgba::BATTLE_TERRAIN_PACKED.iter().find(|(n, ..)| *n == name) else { continue };
            let Some(pixels)=key.as_str().and_then(|id|render(bundle,id)) else{continue};
            let (mx,my)=((w-240)/2,(h-160)/2);
            let mut padded=vec![0;w*h*4];
            for y in 0..h{for x in 0..w{
                let sx=x.saturating_sub(mx).min(239);let sy=y.saturating_sub(my).min(159);
                padded[(y*w+x)*4..(y*w+x+1)*4].copy_from_slice(&pixels[(sy*240+sx)*4..(sy*240+sx+1)*4]);
            }}
            result.insert(name.clone(),BattleTerrainImage{name:native_name,width:w,height:h,pixels:Box::leak(padded.into_boxed_slice())});
        }
    }
    result
}

pub(crate) fn image(name:&str)->Option<&'static BattleTerrainImage>{
    #[cfg(target_os = "none")]
    {
        let _ = name;
        return None;
    }
    #[cfg(not(target_os = "none"))]
    {
    static IMAGES:OnceLock<HashMap<String,BattleTerrainImage>>=OnceLock::new();
    IMAGES.get_or_init(||decode(&serde_json::from_str(crate::studio_preview_resources::pixel_library()).expect("Studio pixel library"))).get(name)
    }
}

#[cfg(test)] mod tests{
    use super::*;
    #[test] fn layers_flips_and_shake_margins(){
        let tile=(0..64).map(|i|if i==0{2}else{1}).collect::<Vec<_>>();
        let mut b=serde_json::json!({"palette":["#000000","#123456","#abcdef"],"tiles":[{"id":"t","pixels":tile}],"metatiles":[{"id":"m","tiles":[{"tile":"t","flip_x":true},{"tile":"t"},{"tile":"t"},{"tile":"t"},null,null,null,null]}],"prefabs":[{"id":"p","width":15,"height":10,"cells":vec!["m";150]}],"battle_backgrounds":{"cave":"p"}});
        let decoded=decode(&serde_json::json!({"tilesets":[b.clone()]}));let image=&decoded["cave"];
        let mx=(image.width-240)/2;let my=(image.height-160)/2;
        let pixel=|x,y|&image.pixels[(y*image.width+x)*4..(y*image.width+x+1)*4];
        assert_eq!(pixel(mx,my),&[0x12,0x34,0x56,255]);
        assert_eq!(pixel(mx+7,my),&[0xab,0xcd,0xef,255]);
        assert_eq!(pixel(0,0),pixel(mx,my));assert_eq!(pixel(image.width-1,image.height-1),pixel(mx+239,my+159));
        b["metatiles"][0]["tiles"][4]=serde_json::json!({"tile":"t"});
        assert_eq!(&render(&b,"p").unwrap()[..4],&[0xab,0xcd,0xef,255]);
        b["prefabs"][0]["cells"][0]=Value::Null;
        assert!(decode(&serde_json::json!({"tilesets":[b]})).is_empty());
    }
}
