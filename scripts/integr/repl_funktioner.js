// Funktionerna som integr körde i sitt REPL. $ är skalet, write/file är filer. Konstanterna: T0 = arbetskopian, MAIN = huvudkopian,
// INT = integrs underlag, PT = mallar/, CL = tjänstens claimed. Läs dem som en beskrivning av stegen, de går inte att köra rakt av.

const gorSpel = async({jobb,plan,bevis,byggjobb,text,rader,liv=false,indata=[]})=>{ // rader: arrayer; tomt = '-'. Spelvakten kommer ur PT/spelvakt.sh
 if(!/^(game|measure)-/.test(jobb)) throw new Error('namnet ska börja med game- eller measure-'); if(liv) throw new Error('liv finns inte här längre'); const own=INT+'/plan/'+jobb;
 await ejSand(`mkdir -m 700 ${own}`,'Skapa planmapp för ett spelkörningsjobb i min underlagsmapp');
 const r=rader.map(x=>x.map(y=>(y===''||y==null)?'-':String(y).trim().replace(/\s*\n\s*/g,' '))); for(const x of r) if(x.some(y=>/\t/.test(y))) throw new Error('tab i '+x[1]);
 await write(own+'/rader.tsv',r.map(x=>x.join('\t')+'\n').join(''));
 let s=await file(PT+'/spel_jobb.sh.mall').text(); const vakt=(await file(PT+'/spelvakt.sh').text()).replace(/\n*$/,'\n'); for(const [k,v] of Object.entries({TEXT:text,JOBB:jobb,OWN:own,TREE:T0,PLAN:plan,BEVIS:bevis,BYGGJOBB:byggjobb,VAKT:vakt})) s=s.replaceAll('@'+k+'@',()=>v);
 if(/@[A-Z]+@/.test(s)) throw new Error('ofylld plats'); await write(own+'/jobb.sh',s);
 for(const f of ['promenad.sh','spel.sh','kor_prov.py','las_prov.py']) await write(own+'/'+f,await file(PT+'/'+f).text());
 await write(own+'/matare.py',(await file(PT+'/matare.py').text()).replace('GOLV = 2.0','GOLV = 3.0  # spelkörningen ger sig före bygget när minnet tryter'));
 await write(own+'/LAS_MIG.md','# '+jobb+'\n\n'+text+'\n');
 const l=[...['jobb.sh','promenad.sh','spel.sh','kor_prov.py','las_prov.py','matare.py','rader.tsv','LAS_MIG.md'].map(f=>own+'/'+f),...indata];
 await write(own+'/indata.sha256',await $`bash -n ${own}/jobb.sh && bash -n ${own}/promenad.sh && bash -n ${own}/spel.sh && sha256sum ${l}`.text()); return own; };

const slaIn54 = async(fran,sha,text)=>{ const nu=(await $`git -C ${T0} rev-parse refs/heads/${G54}`.text()).trim(); const m=await $`git -C ${T0} merge-tree --write-tree --name-only ${nu} ${sha}`.nothrow(); if(m.exitCode) return {konflikt:m.stdout.split('\n\n')[0].split('\n').slice(1).filter(Boolean)}; const tree=m.stdout.trim().split('\n')[0]; const f=`${SP}/m54-${mm54++}.txt`; await write(f,`Merge ${fran} ${sha.slice(0,7)} into vertical/t0-integration\n\n${text}\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>\n`); const c=(await $`git -C ${T0} commit-tree ${tree} -p ${nu} -p ${sha} -F ${f}`.text()).trim(); await $`git -C ${T0} update-ref refs/heads/${G54} ${c} ${nu}`; return {c,stat:(await $`git -C ${T0} diff --shortstat ${nu} ${c}`.text()).trim()}; };

const ihop = async(a,b,rub,txt)=>{ const m=await $`git -C ${T0} merge-tree --write-tree --name-only ${a} ${b}`.nothrow(); if(m.exitCode) return {konflikt:m.stdout.slice(0,1500)}; const f=`${SP}/ihop-${b.slice(0,7)}.txt`; await write(f,`${rub}\n\n${txt}\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>\n`); return {c:(await $`git -C ${T0} commit-tree ${m.stdout.trim().split('\n')[0]} -p ${a} -p ${b} -F ${f}`.text()).trim()}; };

const bygg54 = async(namn,rev)=>{ BAS=YTBYGGEN.at(-1); rev??=(await $`git -C ${T0} rev-parse refs/heads/${G54}`.text()).trim(); if((await $`git -C ${T0} merge-base --is-ancestor ${sp53} ${rev}`.nothrow()).exitCode) throw new Error('saknar 53:s spets'); const fel=[]; for(const [x,v] of Object.entries(PACK54)){ const h=(await $`git -C ${T0} show ${rev}:${x} | sed -n 's/^oid sha256://p'`.text()).trim(); if(h!==v&&!h.startsWith(v)) fel.push([x,h.slice(0,8),v.slice(0,8)]); } if(fel.length) throw new Error(JSON.stringify(fel)); const q=(await $`ls ${MAIN}/logs/capped_verification/pending`.text()).trim(); if(q) throw new Error('kön är inte tom: '+q); const yta=(await $`cat ${INT}/bevis/${BAS}/privat-sokvag.txt`.text()).trim(); return await svit2(namn,rev,BAS,yta); };

const svit2 = async(namn,rev,bas,yta)=>{ const M=yta+'/mal', ut=`${SP}/${namn}-forbered.log`;
  await ejSand(`cd ${INT} && FLYTTA=ja UV_CACHE_DIR=/home/ran/.cache/uv uv run --offline --no-project --no-python-downloads --python /usr/bin/python3 python -I -B ${PT}/helprov_forbered.py ${namn} t29s ${INT}/plan/${namn} ${rev} ${INT}/plan/${bas} ${M} ${T0} > ${ut} 2>&1; echo "SLUT $?" >> ${ut}`,'Låser planen i min egen underlagsmapp',590000);
  const s=await file(ut).text(); if(!/SLUT 0/.test(s)) return s.slice(-900);
  const i=YTBYGGEN.indexOf(bas); if(i<0) throw new Error('basen har inte byggts i ytan: '+bas); const f=await farliga(namn,bas,YTBYGGEN.slice(i+1)); if(f.length) throw new Error(`INTE SKICKAD: cargo skulle hoppa över ${f.length} filer, välj en senare bas: `+f.slice(0,4).join('; '));
  const k=(await skicka(namn,`${INT}/plan/${namn}`)).slice(0,90); YTBYGGEN.push(namn); $`cd ${T0} && bash ${SP}/nu27/vanta.sh ${namn} 20000`.nothrow().timeout(1200).then(()=>{}); return s.split('\n').slice(-3).join(' ')+' '+k; };

const programX = async (svit, kat) => { const W = `${INT}/bevis/${svit}`, Y = (await $`cat ${W}/privat-sokvag.txt`.text()).trim(), D = `${INT}/bevis/${kat}`, h = (await $`grep -hoE ${'deps/cathedralbevy-[0-9a-f]+'} ${W}/workspace.log`.text()).trim().split('\n')[0].slice(5), rev = (await $`cat ${INT}/plan/${svit}/revision.txt`.text()).trim();
  return await ejSand(`set -e; mkdir -m 700 ${D} ${D}/spel ${D}/program; ln ${Y}/mal/debug/cathedralbevy ${D}/spel/cathedralbevy; ln ${Y}/mal/debug/cathedral-headless ${D}/spel/cathedral-headless; ln ${Y}/mal/debug/deps/${h} ${D}/program/${h}; echo ${rev} > ${D}/revision.txt; sha256sum ${D}/spel/cathedralbevy > ${D}/spel/program.sha256; cd ${D}; sha256sum program/${h} spel/cathedral-headless spel/cathedralbevy > program/KLART; cat program/KLART`, 'Gör programmappen som hårda länkar', 120000); };

const programB = async(svit,kat)=>{ const W=`${INT}/bevis/${svit}`, Y=(await $`cat ${W}/privat-sokvag.txt`.text()).trim(), D=`${INT}/bevis/${kat}`; const hh=[...new Set((await $`grep -a -hoE ${'Executable .*src/main.rs.*deps/cathedralbevy-[0-9a-f]+'} ${W}/bygg.log`.nothrow()).stdout.match(/cathedralbevy-[0-9a-f]+/g)||[])]; if(hh.length!==1) throw new Error('provprogrammet: '+JSON.stringify(hh)); const h=hh[0], rev=(await $`cat ${INT}/plan/${svit}/revision.txt`.text()).trim();
  return h+'\n'+await ejSand(`set -e; mkdir -m 700 ${D} ${D}/spel ${D}/program; ln ${Y}/mal/debug/cathedralbevy ${D}/spel/cathedralbevy; ln ${Y}/mal/debug/cathedral-headless ${D}/spel/cathedral-headless; ln ${Y}/mal/debug/deps/${h} ${D}/program/${h}; echo ${rev} > ${D}/revision.txt; sha256sum ${D}/spel/cathedralbevy > ${D}/spel/program.sha256; cd ${D}; sha256sum program/${h} spel/cathedral-headless spel/cathedralbevy > program/KLART; cat program/KLART`,'Gör programmappen som hårda länkar',120000); };

const mat53 = async(n,p52,r52,p53,r53)=>JSON.parse(JSON.stringify(JSON.parse(await file(`${INT}/plan/53/matning53.json`).text())[n]).replaceAll('@P52@',p52).replaceAll('@R52@',r52).replaceAll('@P53@',p53).replaceAll('@R53@',r53));

const forSpel = async(vantaS=20)=>{ const a=JSON.stringify(await pekare()), s=await spelarNu(); await sleep(vantaS*1000); const b=JSON.stringify(await pekare()); const ut={tid:await klnu(),pekareFore:a.slice(0,40),pekareEfter:b.slice(0,40),rordes:a!==b,spelar:!/spelar: nej/.test(s),byggenIgang:(await $`ls ${CL} | while read j; do [ -e ${CL}/$j/result.json ] || echo $j; done`.nothrow()).stdout.trim()}; await lage('kontroll före spelkörning', JSON.stringify(ut)); return ut; };

const packKoll53 = async(rev)=>{ const fel=[]; for(const [x,v] of Object.entries(PACK53)){ const h=(await $`git -C ${T0} show ${rev}:${x} | sed -n 's/^oid sha256://p'`.text()).trim(); if(h!==v&&!h.startsWith(v)) fel.push([x,h.slice(0,8),v.slice(0,8)]); } return fel; };

const skicka = async(namn,plan)=>{
 const src=await file(plan+'/jobb.sh').text(); const dst=`${OWN}/jobs/${namn}.sh`;
 if(await file(dst).exists()) throw new Error('namnet är använt: '+namn);
 await write(dst,src);
 const c=await $`cmp ${dst} ${plan}/jobb.sh && bash -n ${dst} && cd ${plan} && sha256sum --quiet -c indata.sha256 && echo lås ok`.nothrow(); if(c.exitCode) throw new Error(c.output);
 return namn+': '+c.stdout.trim()+' '+(await $`cd ${MAIN} && uv --cache-dir /home/ran/.cache/uv run --no-project --offline python -I -B scripts/capped_verification/worker.py submit --run-name ${namn} --runner ${OWN.slice(MAIN.length+1)}/run_capped.py`.nothrow()).output;
};

const gs2 = async(d)=>{const g={}; for(const p of await bilder(d)){const m=p.split('/'); const l=m.find(x=>x.startsWith('spel-'))||m.at(-3); (g[l.replace('spel-','')]??=[]).push([m.at(-1).replace('.png',''),p]);} return g;};

const karta = async(namn,rader,W=640,K=3)=>{ const o=await mk(namn,rader,W,K); return [o, await tools.Read({file_path:`${SP}/${namn}.jpg`})]; };

const laDag = async(...j)=>{ await tools.Bash({command:`bash ${SP}/nu27/dagvakt.sh ${j.join(' ')}`,description:'Vakta: stanna mina jobb om användaren startar spelet eller en cargo i huvudkopian',timeout:2000,dangerouslyDisableSandbox:true}); };

const gorRelX = async (kat, svit, yta='-') => { const jobb=`s${kat}`, own=`${INT}/plan/${jobb}`, plan=`${INT}/plan/${svit}`, rev=(await file(`${plan}/revision.txt`).text()).trim(), ut=`${INT}/bevis/${kat}`;
  await ejSand(`mkdir -m 700 ${own}`,'Skapa planmapp för releasebygget i min underlagsmapp');
  let s=await file(PT+'/release_jobb.sh.mall').text(); for (const [k,v] of Object.entries({REV:rev,SVIT:svit,JOBB:jobb,OWN:own,PLAN:plan,UT:ut,YTA:yta,TREE:T0})) s=s.replaceAll('@'+k+'@',()=>v);
  if(/@[A-Z]+@/.test(s)) throw new Error('ofylld plats'); await write(own+'/jobb.sh',s);
  for (const x of ['kor_prov.py','las_prov.py','matare.py']) await write(own+'/'+x, await file(PT+'/'+x).text());
  await write(own+'/LAS_MIG.md', `# ${jobb}\n\nReleasebygge av ${rev} ur ${svit}. Programmet: ${ut}\n`);
  await write(own+'/indata.sha256', await $`bash -n ${own}/jobb.sh && sha256sum ${['jobb.sh','kor_prov.py','las_prov.py','matare.py','LAS_MIG.md'].map(x=>own+'/'+x)}`.text()); return own; };
