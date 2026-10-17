export async function mapCapacity({api,id,value,context,apply}){
 const report=await api('map-capacity',{id,value});
 const el=(tag,text)=>{const e=document.createElement(tag);if(text!==undefined)e.textContent=text;return e;};
 const dialog=el('dialog');dialog.className='map-capacity-dialog';dialog.setAttribute('aria-label','地图素材容量');
 const m=report.metatiles,t=report.tiles,p=report.palettes;
 const title=el('h2','地图素材容量');
 const status=el('p',report.fits?'当前素材可装入地图':'当前素材无法装入地图');status.dataset.fits=String(report.fits);
 const table=el('table');
 for(const [name,amount] of [
  ['元瓦片上限',report.limit],['原生公共定义',m.primary_defined],['原生专用定义',m.secondary_defined],
  ['自动地形扩展',m.terrain_extra],['挂载元瓦片',m.mounted],['剩余元瓦片位置',m.free],
  ['地图及边界使用的原生元瓦片种类',m.visible_native],['原生底层图块',t.native_defined],
  ['包含动画的底层保留范围',t.reserved_end],['动画占用的图块位置',t.animation_reserved],
  ['编译后底层图块',t.compiled_total??'编译未通过'],['剩余底层图块位置',t.free??'无法确定'],
  ['原生或手动保留的色板',`${p.native_or_overridden_banks.length} / ${p.limit}`],
  ['自制素材新增色板',p.compiled_allocated_banks.length],
  ['发生颜色匹配的素材',p.color_remapped_assets.join('、')||'无']]){
  const row=el('tr');row.append(el('th',name),el('td',String(amount)));table.append(row);
 }
 const details=el('details'),summary=el('summary','挂载素材明细');details.append(summary);
 for(const pack of report.mounts)details.append(el('p',`${pack.id}：${pack.metatiles} 个元瓦片，${pack.tiles} 个源图块（编译会去重）`));
 const close=el('button','关闭');close.onclick=()=>dialog.close();dialog.onclose=()=>dialog.remove();
 const actions=el('div'),result=el('p'),image=new Image();image.alt='整理素材后的地图预览';image.hidden=true;image.style.cssText='image-rendering:pixelated;max-width:100%;max-height:260px;object-fit:contain';
 let proposal=null;
 if(apply&&context&&!value.source_document&&(value.template_map||context.revision==='new'||id!==value.tileset_map)){
  const trim=el('button','预览尾部清理'),restore=el('button','预览恢复原素材'),accept=el('button','应用素材范围到草稿');accept.disabled=true;restore.disabled=!value.material_trim;
  const preview=async reset=>{accept.disabled=true;trim.disabled=true;restore.disabled=true;proposal=null;image.hidden=true;try{
   const data=await api('content-preview',{plan:{summary:reset?'恢复原素材范围':'清理未使用的素材尾部',operations:[{tool:'map.trim-materials',target:id,args_json:JSON.stringify(reset?{restore:true}:{})}]},context});
   proposal=data.drafts.find(d=>d.table==='maps'&&d.id===id);if(!proposal)throw Error('未收到地图草稿');
   const after=await api('map-capacity',{id,value:proposal.value});
   result.textContent=`整理后：剩余元瓦片 ${after.metatiles.free} 个，剩余底层图块 ${after.tiles.free??'无法确定'} 个。现有图块编号与画面保持；应用后可撤销。`;
   image.src=proposal.image;await image.decode();if(!dialog.isConnected)return;image.hidden=false;accept.disabled=false;
  }catch(e){result.textContent=e.message;}finally{trim.disabled=false;restore.disabled=!value.material_trim;}};
  trim.onclick=()=>preview(false);restore.onclick=()=>preview(true);accept.onclick=()=>{try{apply(proposal.value);dialog.close();}catch(e){result.textContent=e.message;}};
  actions.append(trim,restore,accept);
 }
 dialog.append(title,status,table,details,...report.errors.map(e=>el('p',e)),...report.notes.map(e=>el('p',e)),actions,result,image,close);
 document.body.append(dialog);dialog.showModal();return report;
}
