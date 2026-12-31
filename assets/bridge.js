const open=()=>new Promise(r=>{const q=indexedDB.open('stellar',1);q.onupgradeneeded=()=>q.result.createObjectStore('f',{keyPath:'name'});q.onsuccess=()=>r(q.result)});
const db=await open();
const all=()=>new Promise(r=>{const q=db.transaction('f').objectStore('f').getAll();q.onsuccess=()=>r(q.result)});
const base=n=>n.replace(/\.[^.]+$/,'');
async function songs(){const f=await all(),ly={};for(const x of f)if(/\.(lrc|txt)$/i.test(x.name))ly[base(x.name)]=await x.blob.text();
dioxus.send({songs:f.filter(x=>!/\.(lrc|txt)$/i.test(x.name)).map(x=>({name:base(x.name),url:URL.createObjectURL(x.blob),lrc:ly[base(x.name)]||''}))})}
document.addEventListener('change',e=>{if(e.target.id!='file')return;const t=db.transaction('f','readwrite');for(const f of e.target.files)t.objectStore('f').put({name:f.name,blob:f});t.oncomplete=songs});
await songs();
setInterval(()=>{const a=document.getElementById('au');if(a)dioxus.send({time:a.currentTime})},100);
await new Promise(()=>{});
