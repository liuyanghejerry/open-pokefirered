// One preview uses a fixed operation list and a single source revision.
export function createPreviewReader(api,operations){
 const snapshot=structuredClone(operations);let revision=null,failed=false;
 return async(path,body={})=>{
  if(failed)throw Error('项目内容已变化，请重新预览');
  const projected=path.startsWith('authoring-');
  if(!projected&&path!=='animation-preview')throw Error('预览读取必须使用版本化内容接口');
  const result=await api(path,projected?{...body,operations:structuredClone(snapshot)}:body);
  if(projected){
   if(typeof result.revision!=='string'||!result.revision){failed=true;throw Error('预览响应缺少项目版本，请重新预览');}
   if(revision!==null&&revision!==result.revision){failed=true;throw Error('项目内容已变化，请重新预览');}
   revision=result.revision;
  }
  if(failed)throw Error('项目内容已变化，请重新预览');
  return result;
 };
}
