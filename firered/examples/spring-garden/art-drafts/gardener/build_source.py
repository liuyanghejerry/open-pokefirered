"""Hand-authored gardener clusters, no resizing or quantizing the concept image."""
import json
from pathlib import Path
HERE=Path(__file__).resolve().parent
PALETTE={'O':'#303030','Y':'#E8C878','B':'#B89050','D':'#285848','M':'#488060','H':'#F0E8C8','S':'#E8B088','K':'#705038','L':'#F8D0A0','C':'#A07850'}
HAT=['....OOOOOO....','...OYYYYYBO...','..OYYYYYBBBO..','..ODMMMMDDDO..','.OYYYYYYYBBBO.','OYYYYYYYYBBBBO','.OOOOOOOOOOOO.']
HEAD={
'south':['OKSSSSSSKO','OSOSSSSOSO','OSSSLLSSSO','.OKKSSKKO.','.OSKKKKSO.','..OSSSSO..'],
'north':['OKKKKKKKKO','OKCCCCKKKO','OKCCCCCKKO','.OKCCKKKO.','.OKKKKKKO.','..OKSSKO..'],
'west':['.OKSSKKKKO','OSOSSKKKKO','OLSSSSKKKO','OKKSSSKKO.','.OSSSSKO..','..OSS O...'.replace(' ','K')],
}
BODY={
'south':['.OHDMMHDO.','OHHMYYMDHO','OSHMMMMHSO','OSDMMMMDSO','.ODMMMMDO.','.OMMMMMDO.','..OMDDMO..','..OM..MO..','..OM..MO..','..OK..KO..','.OKK..KKO.'],
'north':['.OHHHHHDO.','OHHMHHMDHO','OSHMMMMHSO','OSDMMMMDSO','.ODMMMMDO.','.OMMMMMDO.','..OMDDMO..','..OM..MO..','..OM..MO..','..OK..KO..','.OKK..KKO.'],
'west':['..ODHHO...','.ODMHHO...','ODMMHHSO..','ODMMHSSO..','.ODMHSSO..','.ODMMDO...','..OMMDO...','..OMMDO...','..OMMDO...','.OKKKO....','OKKKKO....'],
}
# Contact poses keep the hat/head rigid; legs change between the two contact poses.
STRIDES={
'south':[
['..OMDDMO..','.OMM..MO..','.OM...MO..','.OK...KO..','OKKK..OO..'],
['..OMDDMO..','..OM..MMO.','..OM...MO.','..OK...KO.','..OO..KKKO']],
'north':[
['..OMDDMO..','.OMM..MO..','.OM...MO..','.OK...KO..','OKKK..OO..'],
['..OMDDMO..','..OM..MMO.','..OM...MO.','..OK...KO.','..OO..KKKO']],
'west':[
['..OMMDO...','.OM..MDO..','OM...MDO..','OK...KO...','KKO..KKO..'],
['..OMMDO...','..OM.MDO..','..OM..MDO.','.OK...KO..','OKKO..KKO.']],
}
order=[('south',None),('north',None),('west',None),('south',0),('south',1),('north',0),('north',1),('west',0),('west',1)]
frames=[];sheet_layers=[]
for index,(direction,step) in enumerate(order):
 body=list(BODY[direction])
 if step is not None:body[6:]=STRIDES[direction][step]
 hat=list(HAT)
 if direction=='west':hat[4]='OYYYYYYYBBBO..';hat[5]='OYYYYYYYYBBBO.';hat[6]='.OOOOOOOOOOO..'
 layers=[dict(name='Hat',x=1,y=8,rows=hat),dict(name='Face and hair',x=3,y=15,rows=HEAD[direction]),dict(name='Overalls and boots',x=3,y=21,rows=body)]
 for layer in layers:
  assert len(set(map(len,layer['rows'])))==1,(direction,layer)
  assert all(set(row)<=set(PALETTE)|{'.'} for row in layer['rows'])
 frames.append(dict(name=direction+('-idle' if step is None else f'-step-{step+1}'),duration_ms=125,layers=layers))
 for layer in layers:sheet_layers.append(dict(layer,name=f'{index} {direction} / '+layer['name'],x=layer['x']+16*index))
(HERE/'source.pixels.json').write_text(json.dumps(dict(width=16,height=32,palette=PALETTE,frames=frames),indent=2)+'\n')
(HERE/'sheet.pixels.json').write_text(json.dumps(dict(width=144,height=32,palette=PALETTE,frames=[dict(name='nine poses',duration_ms=125,layers=sheet_layers)]),indent=2)+'\n')
