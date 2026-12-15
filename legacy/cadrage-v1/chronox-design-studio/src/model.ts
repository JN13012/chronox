export type ProjectId = 'atrox'|'zeroday'|'formation'|'chronox'|'none';
export type Mode = 'normal'|'partial'|'empty';
export type Segment = {start:number;end:number|null;project:ProjectId};
export type Session = {id:string;start:number;end:number|null;origin:'automatic'|'manual';segments:Segment[]};
export type Coverage = 'observed'|'partial'|'unknown'|'future';
export const PROJECTS: {id:ProjectId;name:string;color:string}[] = [
 {id:'atrox',name:'Atrox',color:'#a78bfa'}, {id:'zeroday',name:'ZeroDay',color:'#37d7e8'}, {id:'formation',name:'Formation',color:'#609afa'}, {id:'chronox',name:'Chronox',color:'#d47be3'}, {id:'none',name:'Non attribué',color:'#8290a9'}];
// Fixed CET reference: mock data only spans November–December 2026 (UTC+01).
export const REF = Date.parse('2026-12-13T22:36:18+01:00');
export const DAY=86400000, MIN=60000;
export const dateKey=(t:number)=>new Date(t+3600000).toISOString().slice(0,10);
export const midnight=(d:string)=>Date.parse(d+'T00:00:00+01:00');
export const addDays=(d:string,n:number)=>new Date(Date.parse(d+'T00:00:00Z')+n*DAY).toISOString().slice(0,10);
export const fmt=(ms:number)=>{const m=Math.floor(Math.max(0,ms)/MIN);return `${Math.floor(m/60)}h ${String(m%60).padStart(2,'0')}`};
export const clock=(ms:number)=>{const s=Math.floor(Math.max(0,ms)/1000);return [Math.floor(s/3600),Math.floor(s/60)%60,s%60].map(n=>String(n).padStart(2,'0')).join(':')};
export const time=(t:number)=>new Date(t+3600000).toISOString().slice(11,16);
export const dateLabel=(d:string)=>new Intl.DateTimeFormat('fr-FR',{day:'numeric',month:'short',timeZone:'UTC'}).format(new Date(d+'T12:00:00Z'));
export function weekStart(d:string){return addDays(d,-((new Date(d+'T12:00:00Z').getUTCDay()+6)%7));}
export function coverage(d:string,mode:Mode,asOf:number):Coverage {
 if(d>dateKey(asOf))return 'future'; if(mode==='empty'||d<'2026-11-01')return 'unknown';
 if(mode==='partial'&&['2026-12-03','2026-12-08','2026-11-20'].includes(d))return 'unknown';
 if((mode==='partial'&&d==='2026-12-10')||d===dateKey(asOf))return 'partial';return 'observed';
}
const mk=(id:string,start:number,end:number|null,project:ProjectId,origin:Session['origin']='automatic'):Session=>({id,start,end,origin,segments:[{start,end,project}]});
export function generate(mode:Mode):Session[]{
 if(mode==='empty')return [];const out:Session[]=[];let serial=0;
 const week=[665,792,738,824,590,738];const counts=[7,8,7,8,7,8];
 for(let d='2026-11-01',i=0;d<'2026-12-13';d=addDays(d,1),i++){
  if(coverage(d,mode,REF)==='unknown')continue;
  const wi= Math.round((midnight(d)-midnight('2026-12-07'))/DAY);
  const total=wi>=0?week[wi]:(i%11===0?0:340+(i*137)%400);if(!total)continue;
  const n=wi>=0?counts[wi]:4+(i%3);let cursor=midnight(d)+(7*60+20)*MIN;
  for(let j=0;j<n;j++){const dur=Math.floor(total/n)+(j<total%n?1:0);const end=cursor+dur*MIN;
   out.push(mk(`s${++serial}`,cursor,end,PROJECTS[(i*3+j*2)%5].id,j===2&&i%4===0?'manual':'automatic'));cursor=end+(12+(j*13+i)%22)*MIN;}
 }
 const d=midnight('2026-12-13');const def:[number,number,ProjectId][]=[[9*60+6,50,'formation'],[10*60+12,70,'atrox'],[14*60+20,42,'none'],[15*60+14,324.7,'zeroday']];
 def.forEach(([start,dur,p])=>out.push(mk(`s${++serial}`,d+start*MIN,d+(start+dur)*MIN,p)));
 out.push(mk('active-0',d+(20*60+40)*MIN,null,'chronox'));return out;
}
export const overlap=(start:number,end:number,a:number,b:number)=>Math.max(0,Math.min(end,b)-Math.max(start,a));
export function stats(sessions:Session[],a:number,b:number,asOf:number){
 const end=Math.min(b,asOf), durations=sessions.map(s=>overlap(s.start,s.end??asOf,a,end)).filter(x=>x>0);
 const total=durations.reduce((x,y)=>x+y,0);return{total,count:durations.length};
}
export function daily(sessions:Session[],d:string,mode:Mode,asOf:number){let c=coverage(d,mode,asOf);const total=stats(sessions,midnight(d),midnight(addDays(d,1)),asOf).total;if(c==='unknown'&&total>0)c='partial';return{date:d,coverage:c,value:c==='unknown'||c==='future'?null:total};}
export function days(sessions:Session[],d:string,n:number,mode:Mode,asOf:number){return Array.from({length:n},(_,i)=>daily(sessions,addDays(d,i),mode,asOf));}
export function moving(sessions:Session[],date:string,n:number,mode:Mode,asOf:number){const ds=days(sessions,addDays(date,1-n),n,mode,asOf);const known=ds.filter(x=>x.value!==null);return {value:known.length?known.reduce((a,x)=>a+(x.value??0),0)/known.length:null,partial:known.length<n||known.some(x=>x.coverage==='partial')};}
export function projectStats(sessions:Session[],a:number,b:number,asOf:number){return PROJECTS.map(p=>({...p,total:sessions.reduce((sum,s)=>sum+s.segments.filter(z=>z.project===p.id).reduce((n,z)=>n+overlap(z.start,z.end??asOf,a,Math.min(b,asOf)),0),0)}));}
export function changeProject(sessions:Session[],now:number,project:ProjectId){return sessions.map(s=>{if(s.end!==null)return s;const last=s.segments[s.segments.length-1];if(last.project===project)return s;const next={start:now,end:null,project};return{...s,segments:last.start===now?[...s.segments.slice(0,-1),next]:[...s.segments.slice(0,-1),{...last,end:now},next]};});}
export function pause(sessions:Session[],now:number){return sessions.map(s=>s.end===null?{...s,end:now,segments:s.segments.map(z=>z.end===null?{...z,end:now}:z)}:s);}
export function resume(sessions:Session[],now:number,p:ProjectId){return [...sessions,mk('sim-'+now+'-'+sessions.length,now,null,p)];}
