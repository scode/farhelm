// All times are seconds on the sample session clock. Seeking must produce the
// same transcript as playback, including when we go back across a permission.
const el = id => document.getElementById(id)
const all = selector => [...document.querySelectorAll(selector)]
const timed = all('[data-start]')
const streams = all('[data-stream]').map(node => [node,node.textContent,...node.dataset.stream.split(',').map(Number)])
const chapters = all('[data-jump]')
const manual = new Set()
const promptText = el("typed").textContent
let t=-10, playing=!matchMedia('(prefers-reduced-motion: reduce)').matches, denied=false
let last=performance.now(), follow=true

function duration(seconds){
  const n=Math.floor(seconds)
  return n<60 ? n+'s' : Math.floor(n/60)+'m'+(n%60?' '+n%60+'s':'')
}
function clock(seconds){
  return new Date((14*3600+360+Math.floor(seconds))*1000).toISOString().slice(11,19)
}
function put(id,value,css){
  const node=el(id)
  if(node.textContent!==value) node.textContent=value
  if(css!==undefined) node.className=css
}

// The age of a message and the time spent on a task answer different questions.
// During streaming the final reply has no completion timestamp yet.
function stamps(){
  for(const node of all('time')){
    const at=Number(node.dataset.at), age=t-at
    node.title=clock(at)+' local time'
    node.textContent=age<0?'writing…':el('clock').selectedIndex?clock(at):
      age<5?'now':age<60?Math.floor(age)+'s ago':Math.floor(age/60)+'m ago'
  }
  for(const node of all('[data-span]')){
    const [a,b]=node.dataset.span.split(',').map(Number)
    node.textContent=duration(Math.max(0,Math.min(t,b)-a))
    node.title=clock(a)+' – '+(t<b?'now':clock(b))
  }
}

// Only move the group at delegation or completion. Rebuilding the rows
// on every tick would interrupt selection and keyboard navigation.
function roster(){
  const parent=el(t<47 && !el('where').selectedIndex?'dock':'inline')
  if(el('agents').parentNode!==parent) parent.append(el('agents'))
  put('count',t<26?'· 2 running':denied?'· stopped':t<32?'· 1 running · 1 waiting':t<35?'· 1 done · 1 waiting':t<46?'· 1 done · 1 running':'· 2 done')
  put('traceState',denied&&t<32?'Stopped':t<20?'Searching for quota':t<27?'Reading src/config.ts':t<32?'Checking src/quota.ts':'✓ Only undefined means unlimited',t>=32?'ok':'')
  put('testState',denied?'Denied · test saved':t<20?'Reading quota.test.ts':t<26?'Adding zero case':t<35?'Waiting for approval':t<45?'Running npm test -- quota':t<46?'Reporting failure':'✓ Reproduced · +3 lines',denied||t>=26&&t<35?'wait':t>=46?'ok':'')
}

function draw(){
  const waiting=t>=26&&t<35, done=t>=80
  const expanded=el('density').selectedIndex
  el('screen').classList.toggle('paused',!playing)
  for(const node of timed) node.hidden=t<Number(node.dataset.start)||t>=Number(node.dataset.end??Infinity)
  for(const [node,full,a,b] of streams){
    const offset=typed()&&a===14?4:0
    node.textContent=full.slice(0,Math.max(0,Math.ceil(full.length*(t-a+offset)/(b-a))))
  }
  for(const [id,open] of Object.entries({reads:expanded,edit:expanded||t<61,run:expanded||t<72,fail:true})){
    if(!manual.has(id)) el(id).open=Boolean(open)
  }
  el('ask').hidden=!waiting||denied
  el('denied').hidden=!denied
  drawVoice()
  put('state',denied?'■ Stopped':t<4||done?'● Ready':waiting?'◆ Needs approval':'● Working',waiting||denied?'wait':done||t<4?'ok':'blue')
  put('elapsed',t<4?'':duration(Math.min(t,80)-4)+' total')
  put('plan',t<14||denied?'':'plan '+(t<45?0:t<60?1:t<72?2:3)+'/3')
  put('readTitle',t<19?'Searching for canUpload':t<21?'Reading src/upload.ts':t<23?'Reading src/quota.ts':'Read 2 files · 1 search')
  put('editTitle',t<60?'Editing':'Edited')
  put('runTitle',t<72?'Running':'✓ 6 passed ·',t<72?'blue':'ok')
  const activity=t<4?'Ready':t<10?'Thinking':t<14?'Writing':t<23?'Inspecting upload limits':t<29?'Writing':t<35?'Waiting for approval':t<45?'Waiting for Tests':t<48?'Thinking':t<54?'Writing':t<61?'Applying fix':t<72?'Checking the fix':'Writing'
  put('live',activity+' · '+duration(t-[0,4,10,14,23,29,35,45,48,54,61,72].filter(s=>s<=t).pop()))
  el('live').hidden=t<4||done||denied||waiting||activity==='Writing'
  put("hint",!el("voice").hidden?"Esc cancel voice":t<4||done||denied?'Enter send · Shift+Enter newline':waiting?'Choose an answer':'Esc interrupt')
  roster()
  stamps()
  put("play",cancelled||overlap&&voiceTime>=4||denied||done?'Replay':playing?'Pause':'Play')
  put('position',t>80?'+3 min':new Date((Math.min(t,80)-startTime())*1000).toISOString().slice(14,19)+(typed()?" / 01:20":" / 01:30"))
  el('seek').value=Math.min(80,t)
  const current=chapters.filter(node=>Number(node.dataset.jump)<=t).pop()
  for(const node of chapters) node.classList.toggle('active',!overlap&&node===current)
  if(follow) el('log').scrollTop=el('log').scrollHeight
}

function seek(value,run=false){
  resetCapture()
  denied=false
  follow=true
  t=value
  playing=run
  last=performance.now()
  draw()
}
function restart(){
  manual.clear()
  for(const id of ['trace','tests']) el(id).open=false
  seek(startTime(),true)
}
el('play').onclick=()=>{
  if(t>=80||denied||cancelled||overlap&&voiceTime>=4) return restart()
  playing=!playing
  last=performance.now()
  draw()
}
el('reset').onclick=restart
el('seek').oninput=event=>seek(Number(event.target.value))
for(const node of chapters) node.onclick=()=>seek(Number(node.dataset.jump))
el("allow").onclick=()=>answer(true)
el("deny").onclick=()=>answer(false)
for(const node of all(".choices select")) node.onchange=draw
el('defaults').onclick=()=>{
  for(const node of all('.choices select')) node.selectedIndex=0
  manual.clear()
  draw()
}
for(const node of all('summary')) node.onclick=()=>manual.add(node.parentElement.id)
el('log').onscroll=event=>{
  const log=event.target
  follow=log.scrollTop+log.clientHeight>=log.scrollHeight-3
}
// The second recording runs inside the approval scene. Hold the decision
// open at the end so the reviewer can inspect the unsent attachment.
const typed=()=>el('mode').selectedIndex===2
const startTime=()=>typed()?0:-10
let retained=false, overlap=false, voiceTime=-10, cancelled=false, removed=false, stopAt=1
const inputs=[el('device'),el('restMic')]
for(const picker of inputs){
  for(const name of ['System Default','Built-in Mic','USB Mic','USB Mic offline']) picker.add(new Option(name))
  picker.onchange=()=>{
    const recover=inputs.some(other=>other!==picker&&other.selectedIndex===3)
    if(recover&&!el("voice").hidden){
      if(overlap) voiceTime=-10
      else t=-10
      playing=true
      last=performance.now()
    }
    for(const other of inputs) other.selectedIndex=picker.selectedIndex
    draw()
  }
}
const bars=Array.from({length:17},()=>el('level').appendChild(document.createElement('span')))
function resetCapture(){
  retained=overlap=cancelled=removed=false
  stopAt=1
  voiceTime=-10
}
function advance(seconds){
  if(overlap){
    voiceTime=Math.min(4,voiceTime+seconds)
    if(t>=35) t+=seconds
    else t=26+(voiceTime+10)*.6
    if(voiceTime>=4) playing=false
  }else t=Math.min(80,t+seconds)
}
function drawVoice(){
  const v=overlap?voiceTime:t
  const holding=el('mode').selectedIndex===1
  const active=!typed()&&!cancelled&&v<stopAt
  const missing=active&&el('device').selectedIndex===3
  const opening=active&&!missing&&v< -7
  const listening=active&&!missing&&!opening
  const saved=retained||overlap&&v>=4
  if(missing) playing=false
  el('screen').classList.toggle('opening',opening)
  el('screen').classList.toggle('listening',listening)
  el('voice').hidden=!active
  el('voice').classList.toggle('missing',missing)
  put('micStatus',missing?'USB Mic disconnected · choose an input':opening?'Opening microphone…':'Listening — speak now')
  el('holdHint').hidden=!holding||missing
  el('sendVoice').hidden=!listening||holding
  el('cancelVoice').hidden=holding&&!missing
  el('level').hidden=el('elapsedMic').hidden=!listening
  put('elapsedMic',duration(v+7))
  // Synthetic speech envelope. The replay never opens a media device.
  const phase=matchMedia('(prefers-reduced-motion: reduce)').matches?1:Math.floor(v*10)
  bars.forEach((bar,i)=>{
    bar.style.height=3+19*Math.abs(Math.sin(phase*.24)*Math.cos(i*.72+phase*.41))+'px'
  })
  el('upload').hidden=!cancelled&&(typed()||v<stopAt||v>=4)
  put('upload',cancelled?'Recording discarded · nothing sent':'Attaching voice-'+(overlap?2:1)+'.wav…')
  el("saved").hidden=!saved
  put("draftStatus",removed?"Draft · audio removed":retained||t>=35?"Draft · review before sending":"Draft · approval pending")
  el('chip').hidden=removed
  put("draft",typed()&&t<4?promptText.slice(0,Math.floor(t*19)):(overlap||retained)?"Keep the existing API. "+(saved?el("preamble").textContent:""):"")
  el('typed').hidden=!typed()
  el('audio').hidden=el('echo').hidden=typed()
  put("length",duration((overlap?1:stopAt)+7))
  el('overlap').classList.toggle('active',overlap)
  el('seek').min=startTime()
  for(const node of chapters) node.hidden=typed()&&Number(node.dataset.jump)<0
}
el('mode').onchange=restart
el('overlap').onclick=()=>{
  if(typed()) el('mode').selectedIndex=0
  resetCapture()
  overlap=true
  denied=false
  t=26
  follow=playing=true
  last=performance.now()
  draw()
}
el('sendVoice').onclick=()=>{
  stopAt=overlap?voiceTime:t
  if(overlap) voiceTime=1
  else t=1
  playing=true
  last=performance.now()
  draw()
}
el('cancelVoice').onclick=()=>{
  cancelled=true
  playing=false
  draw()
}
document.addEventListener('keydown',event=>{
  if(event.key==='Escape'&&!el('voice').hidden&&event.target.tagName!=='SELECT') el('cancelVoice').click()
})
el('chip').onclick=()=>{removed=true;draw()}
draw()
setInterval(()=>{
  const now=performance.now()
  if(playing&&!document.hidden){
    advance(Math.min(250,now-last)*parseInt(el("speed").value)/1000)
    if(t>=80) playing=false
    draw()
  }
  last=now
},80)

// Answering a tool request must leave the voice draft alone. The demo
// returns to the main timeline with the attachment still in the editor.
function answer(allow){
  if(allow&&overlap&&!cancelled&&voiceTime<4){
    t=35
    playing=true
    last=performance.now()
    draw()
    return
  }
  cancelled=false
  if(overlap){
    retained=voiceTime>=4
    overlap=false
    stopAt=1
  }
  denied=!allow
  if(allow) t=35
  playing=allow
  last=performance.now()
  draw()
}
