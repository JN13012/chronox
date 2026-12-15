export type Ambience='Auto'|'Aube'|'Jour'|'Crépuscule'|'Nuit';
export type Prefs={ambience:Ambience;intensity:number;opacity:number;accent:string;font:number;gap:number;density:'compact'|'normal'|'airy';sidebar:boolean;heatmap:boolean;recent:boolean;goals:boolean;trophies:boolean;projects:boolean;motion:boolean;frame:number;data:'normal'|'partial'|'empty'};
export const DEFAULT:Prefs={ambience:'Nuit',intensity:78,opacity:88,accent:'#a78bfa',font:100,gap:16,density:'normal',sidebar:true,heatmap:false,recent:false,goals:false,trophies:false,projects:true,motion:true,frame:0,data:'normal'};
export const ACCENTS=['#a78bfa','#38d6e8','#77aaff','#d989e9'];
const clamp=(x:unknown,a:number,b:number,f:number)=>typeof x==='number'&&Number.isFinite(x)?Math.max(a,Math.min(b,x)):f;
export function normalize(raw:unknown):Prefs{const r=(raw&&typeof raw==='object'?raw:{}) as Partial<Prefs>;const d={...DEFAULT};for(const k of ['sidebar','heatmap','recent','goals','trophies','projects','motion'] as const)if(typeof r[k]==='boolean')d[k]=r[k]!;
 if(['Auto','Aube','Jour','Crépuscule','Nuit'].includes(r.ambience??''))d.ambience=r.ambience!;if(ACCENTS.includes(r.accent??''))d.accent=r.accent!;
 if(['compact','normal','airy'].includes(r.density??''))d.density=r.density!;if(['normal','partial','empty'].includes(r.data??''))d.data=r.data!;
 if([0,1920,1440,1280,1024].includes(r.frame??-1))d.frame=r.frame!;
 d.intensity=clamp(r.intensity,0,100,d.intensity);d.opacity=clamp(r.opacity,70,100,d.opacity);d.font=clamp(r.font,90,120,d.font);d.gap=clamp(r.gap,8,28,d.gap);return d;}
export const STORAGE='chronox.studio.v1';
export function load(){try{return normalize(JSON.parse(localStorage.getItem(STORAGE)||'null'));}catch{return {...DEFAULT};}}
