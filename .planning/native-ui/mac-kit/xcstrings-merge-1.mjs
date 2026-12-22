import fs from 'node:fs'
import {execFileSync as x} from 'node:child_process'
const f='apps/mac/Sources/OrreryUI/Resources/Localizable.xcstrings'
const raw=n=>x('git',['show',`:${n}:${f}`],{maxBuffer:1<<28}).toString()
const R=[1,2,3].map(raw),[b,o,t]=R.map(s=>JSON.parse(s))
const S=JSON.stringify,out={}
let clash=[]
for(const k of new Set([...Object.keys(o.strings),...Object.keys(t.strings)])){
 const B=S(b.strings[k]),O=S(o.strings[k]),T=S(t.strings[k])
 let v
 if(O===T)v=o.strings[k]; else if(O===B)v=t.strings[k]; else if(T===B)v=o.strings[k]; else {clash.push(k);v=o.strings[k]}
 if(v!==undefined)out[k]=v
}
const fmt=[[2,': '],[2,' : ']].map(([i,sep])=>j=>S(j,null,i).replace(/^(\s*"(?:[^"\\]|\\.)*"): /gm,`$1${sep}`))
const nl=R[1].endsWith('\n')?'\n':''
const pick=fmt.find(g=>g(o)+nl===R[1])
const m={...o,strings:out}
fs.writeFileSync(f,(pick??fmt[1])(m)+nl)
console.log({clash,exact:!!pick,base:Object.keys(b.strings).length,ours:Object.keys(o.strings).length,theirs:Object.keys(t.strings).length,merged:Object.keys(out).length})
