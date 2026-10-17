const fs=require('node:fs'),assert=require('node:assert/strict');
(async()=>{const {scriptOperandChoices:merge}=await import(require('node:url').pathToFileURL(require('node:path').resolve('firered/crates/firered-web/web/studio/script-flow.js')).href);
 const meta={choices:{trainers:{TRAINER_YOUNGSTER_BEN:'BEN',TRAINER_BEN:'JACK'},items:{ITEM_POTION:'POTION'}},identities:{trainers:{'1':'TRAINER_YOUNGSTER_BEN',YOUNGSTER_BEN:'TRAINER_YOUNGSTER_BEN','99':'TRAINER_BEN',BEN:'TRAINER_BEN'},items:{'13':'ITEM_POTION',POTION:'ITEM_POTION'}}};const original=structuredClone(meta);
 assert.deepEqual(merge(meta,[{table:'trainers',id:'99',value:{_studio_delete:true}}]).trainers,{TRAINER_YOUNGSTER_BEN:'BEN'});
 assert.deepEqual(merge(meta,[{table:'trainers',id:'1',value:{id:'YOUNGSTER_BEN',name:'RENAMED'}}]).trainers,{TRAINER_BEN:'JACK',TRAINER_YOUNGSTER_BEN:'RENAMED'});
 assert.deepEqual(merge(meta,[{table:'items',id:'13',value:{_studio_delete:true}}]).items,{});
 assert.equal(merge(meta,[{table:'items',id:'POTION',value:{name:'POTION',display:'TONIC'}}]).items.ITEM_POTION,'TONIC');assert.deepEqual(meta,original);assert.deepEqual(merge(meta,[]),original.choices);console.log('Stable symbols, numeric deletion, display edits, undo and immutable source passed.');})().catch(e=>{console.error(e);process.exit(1)});
