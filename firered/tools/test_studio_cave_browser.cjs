const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright'),assert=require('node:assert/strict');
(async()=>{const browser=await chromium.launch({headless:true});const page=await browser.newPage({viewport:{width:1680,height:1100}}),errors=[];page.on('pageerror',e=>errors.push(e.message));try{
 await page.goto((process.env.STUDIO_URL||'http://127.0.0.1:8080')+'/studio/');await page.getByRole('button',{name:'地图制作',exact:true}).click();assert.equal(await page.getByRole('button',{name:'专项工坊',exact:true}).count(),0);
 await page.locator('#search').fill('Johto_Azalea_SlowpokeWell_B1F');await page.getByRole('button',{name:'Johto_Azalea_SlowpokeWell_B1F',exact:true}).click();await page.locator('#cave-controls').waitFor();await page.locator('#zoom').selectOption('2');
 const original=await page.evaluate(async()=>{const r=await fetch('/api/studio/map?id=Johto_Azalea_SlowpokeWell_B1F');return(await r.json()).authoring.document;});
 let target;for(let y=1;y<17&&!target;y++)for(let x=1;x<19;x++)if(original.terrain[y][x]==='.'&&![[17,15],[7,11],[7,4],[6,2],[16,14]].some(p=>p[0]===x&&p[1]===y)){target=[x,y];break;}
 if(process.env.STUDIO_CAVE_WATER)target=[2,2];const material=process.env.STUDIO_CAVE_WATER?'~':',';
 assert(target);await page.locator('#terrain-brush').selectOption('cave:'+material);await page.locator('#terrain-brush').dispatchEvent('change');const b=await page.locator('#map').boundingBox();await page.mouse.click(b.x+(target[0]+.5)*32,b.y+(target[1]+.5)*32);
 const draft=()=>page.evaluate(()=>JSON.parse(localStorage.getItem('firered.studio.draft.v1.maps.Johto_Azalea_SlowpokeWell_B1F'))?.value);
 assert.equal((await draft()).source_document.terrain[target[1]][target[0]],material);await page.locator('#undo').click();assert(!(await draft()));await page.locator('#redo').click();assert.equal((await draft()).source_document.terrain[target[1]][target[0]],material);
 await page.waitForFunction(()=>!document.querySelector('#cave-issues').textContent.includes('正在'));await page.screenshot({path:'/tmp/firered-studio-cave.png'});
 if(process.env.STUDIO_CAVE_WATER)assert.equal((await page.locator('#cave-issues').innerText()).includes('南侧'),false);
 await page.locator('#cave-lab').click();await page.locator('#cave-lab-dialog[open]').waitFor();await page.locator('#close-cave-lab').click();
 let saved;await page.route('**/api/studio/save-map',route=>{saved=route.request().postDataJSON();return route.fulfill({json:{revision:'test-only'}});});await page.locator('#save').click();await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('已保存'));assert.equal(saved.source_document.terrain[target[1]][target[0]],material);
 assert.deepEqual(errors,[]);console.log('Cave browser passed: integrated brushes, preview, undo/redo, sample, source save payload; no source files written');
}finally{await browser.close();}})().catch(e=>{console.error(e);process.exit(1);});
