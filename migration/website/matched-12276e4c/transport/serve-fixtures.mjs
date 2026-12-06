import fs from 'node:fs';
import {createServer} from 'node:http';
import path from 'node:path';
import {gzipSync} from 'node:zlib';
const rows=JSON.parse(fs.readFileSync('source-proof.json')).rows;
const listeners=[];
for(const [i,mode] of ['highlighted-raw','plain-raw','highlighted-gzip','plain-gzip'].entries()){
 const files=new Map();
 for(const r of rows){
  const tree=mode.startsWith('highlighted')?'old':'plain';
  const raw=fs.readFileSync(path.join(tree,'dist',r.relative));
  files.set('/ecspect/'+r.relative.replace(/index\.html$/,''),{raw,compressed:gzipSync(raw,{level:6})});
 }
 const server=createServer((req,res)=>{
  const item=files.get(req.url);
  if(!item){res.writeHead(404).end();return;}
  const zipped=mode.endsWith('gzip')&&/\bgzip\b/i.test(req.headers['accept-encoding']||'');
  const bytes=zipped?item.compressed:item.raw;
  const headers={'Content-Type':'text/html; charset=utf-8','Content-Length':bytes.length,'Vary':'Accept-Encoding'};
  if(zipped) headers['Content-Encoding']='gzip';
  res.writeHead(200,headers).end(bytes);
 });
 server.listen(8540+i,'127.0.0.1');listeners.push(server);
}
process.on('SIGTERM',()=>listeners.forEach(s=>s.close()));
