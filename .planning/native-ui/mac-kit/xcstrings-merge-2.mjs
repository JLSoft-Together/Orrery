import fs from 'node:fs'
import {execFileSync as x} from 'node:child_process'
const f='apps/mac/Sources/OrreryUI/Resources/Localizable.xcstrings'
const raw=n=>x('git',['show',`:${n}:${f}`],{maxBuffer:1<<28}).toString()
const parse=s=>{
 const L=s.split('\n'),h=L.indexOf('  "strings": {'),head=L.slice(0,h+1),m=new Map()
 let i=h+1
 while(L[i]!=='  },'){const st=i,k=/^    ("(?:[^"\\]|\\.)*") ?: \{(\},?)?/.exec(L[i]);if(!k)throw new Error('line '+i+L[i])
  if(!k[2]) while(!/^    \},?$/.test(L[i])) i++
  m.set(JSON.parse(k[1]),L.slice(st,i+1).join('\n').replace(/,$/,''));i++}
 return {head,m,tail:L.slice(i)}
}
const [b,o,t]=[1,2,3].map(n=>parse(raw(n)))
let add=0,chg=0,del=0
for(const [k,v] of t.m){ if(!b.m.has(k)){if(!o.m.has(k)){o.m.set(k,v);add++}} else if(b.m.get(k)!==v){o.m.set(k,v);chg++} }
for(const k of b.m.keys()) if(!t.m.has(k)&&o.m.delete(k)) del++
const out=[...o.head,[...o.m.values()].join(',\n'),...o.tail].join('\n')
const before=JSON.stringify(JSON.parse(fs.readFileSync(f,'utf8')).strings,(k,v)=>v&&typeof v==='object'&&!Array.isArray(v)?Object.fromEntries(Object.entries(v).sort()):v)
const after=JSON.stringify(JSON.parse(out).strings,(k,v)=>v&&typeof v==='object'&&!Array.isArray(v)?Object.fromEntries(Object.entries(v).sort()):v)
if(before!==after)throw new Error('content differs from key merge')
fs.writeFileSync(f,out);console.log({add,chg,del,total:o.m.size})
