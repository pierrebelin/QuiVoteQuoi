// Exporte le carrousel (PNG) et le réel (MP4 H.264 + AAC) depuis render.html, via Edge headless.
import { spawn } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'

const DIR = path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1'))
const OUT = process.argv[2]
const FPS = 30
const SR = 44100
fs.mkdirSync(path.join(OUT, 'carrousel'), { recursive: true })
fs.mkdirSync(path.join(DIR, 'frames'), { recursive: true })

/* Voix : une piste par écran, silence de fin retiré. */
function lireWav(f) {
  const b = fs.readFileSync(f)
  let o = 12
  while (b.toString('ascii', o, o + 4) !== 'data') o += 8 + b.readUInt32LE(o + 4)
  const n = b.readUInt32LE(o + 4) / 2
  const s = new Int16Array(n)
  for (let i = 0; i < n; i++) s[i] = b.readInt16LE(o + 8 + i * 2)
  let fin = n
  while (fin > 0 && Math.abs(s[fin - 1]) < 250) fin--
  let debut = 0
  while (debut < fin && Math.abs(s[debut]) < 250) debut++
  return s.subarray(Math.max(0, debut - 800), Math.min(n, fin + 2000))
}
const voix = [0, 1, 2, 3, 4, 5].map((i) => lireWav(path.join(DIR, `voix${i}.wav`)))
const AVANT = 0.25
const DUR = voix.map((v, i) => Math.max(2.4, AVANT + v.length / SR + (i === 5 ? 1.4 : 0.45)))
const TOTAL = DUR.reduce((a, b) => a + b, 0)
const pcm = new Int16Array(Math.ceil(TOTAL * SR))
let debut = 0
voix.forEach((v, i) => {
  pcm.set(v, Math.round((debut + AVANT) * SR))
  debut += DUR[i]
})
console.log('durées', DUR.map((d) => d.toFixed(2)).join(' '), 'total', TOTAL.toFixed(2))

const html = fs.readFileSync(path.join(DIR, 'render.html'), 'utf8').replace('/*DUR*/', JSON.stringify(DUR))
const page = path.join(DIR, 'render-run.html')
fs.writeFileSync(page, html)

/* Edge headless piloté en CDP. */
const port = 9338
const edge = spawn('C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', [
  '--headless=new', `--remote-debugging-port=${port}`, `--user-data-dir=${path.join(DIR, 'profil2')}`,
  '--hide-scrollbars', '--no-first-run', '--window-size=1200,2100', 'about:blank',
], { stdio: 'ignore' })
let cible
for (let k = 0; k < 50 && !cible; k++) {
  await new Promise((r) => setTimeout(r, 300))
  try {
    cible = (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).find((t) => t.type === 'page')
  } catch {}
}
const ws = new WebSocket(cible.webSocketDebuggerUrl)
await new Promise((r) => ws.addEventListener('open', r, { once: true }))
let id = 0
const attentes = new Map()
const evenements = []
ws.addEventListener('message', (e) => {
  const m = JSON.parse(e.data)
  if (m.id && attentes.has(m.id)) {
    const { ok, ko } = attentes.get(m.id)
    attentes.delete(m.id)
    m.error ? ko(new Error(JSON.stringify(m.error))) : ok(m.result)
  } else if (m.method) evenements.push(m)
})
const cdp = (method, params = {}) =>
  new Promise((ok, ko) => {
    const n = ++id
    attentes.set(n, { ok, ko })
    ws.send(JSON.stringify({ id: n, method, params }))
  })
const js = async (expression) => {
  const r = await cdp('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })
  if (r.exceptionDetails) throw new Error(JSON.stringify(r.exceptionDetails).slice(0, 800))
  return r.result.value
}

try {
  await cdp('Page.enable')
  await cdp('Runtime.enable')
  await cdp('Emulation.setDeviceMetricsOverride', { width: 1200, height: 2100, deviceScaleFactor: 1, mobile: false })
  await cdp('Page.navigate', { url: 'file:///' + page.replace(/\\/g, '/') })
  for (let k = 0; k < 100 && !evenements.some((e) => e.method === 'Page.loadEventFired'); k++)
    await new Promise((r) => setTimeout(r, 200))
  await js('document.fonts.ready.then(()=>document.fonts.check("800 40px Inter"))').then((f) => console.log('Inter chargée :', f))
  await js('new Promise(r=>setTimeout(r,500))')

  /* Carrousel : les images 1 à 4 et 6 ; la 5 n'existe que s'il y a un exposé. */
  const rects = await js(`[...document.querySelectorAll('#strip .sl:not(.cond)')].map(e=>{const r=e.getBoundingClientRect();return {x:r.x+scrollX,y:r.y+scrollY,width:r.width,height:r.height}})`)
  for (let i = 0; i < rects.length; i++) {
    const { data } = await cdp('Page.captureScreenshot', { format: 'png', clip: { ...rects[i], scale: 1 }, captureBeyondViewport: true })
    fs.writeFileSync(path.join(OUT, 'carrousel', `${i + 1}.png`), Buffer.from(data, 'base64'))
  }
  console.log('carrousel :', rects.map((r) => `${r.width}x${r.height}`).join(' '))

  /* Réel : encodage dans la page (WebCodecs + mp4-muxer). */
  const config = await js(`(async()=>{
    for (const codec of ['avc1.640028','avc1.4d0028','avc1.42e028']) {
      const v={codec,width:1080,height:1920,bitrate:8e6,framerate:${FPS},avc:{format:'avc'}};
      if((await VideoEncoder.isConfigSupported(v)).supported){
        const a={codec:'mp4a.40.2',sampleRate:${SR},numberOfChannels:1,bitrate:128000};
        const aOk=(await AudioEncoder.isConfigSupported(a)).supported;
        window.muxer=new Mp4Muxer.Muxer({target:new Mp4Muxer.ArrayBufferTarget(),video:{codec:'avc',width:1080,height:1920,frameRate:${FPS}},audio:aOk?{codec:'aac',numberOfChannels:1,sampleRate:${SR}}:undefined,fastStart:'in-memory'});
        window.venc=new VideoEncoder({output:(c,m)=>muxer.addVideoChunk(c,m),error:e=>window.err=String(e)});
        venc.configure(v);
        if(aOk){window.aenc=new AudioEncoder({output:(c,m)=>muxer.addAudioChunk(c,m),error:e=>window.err=String(e)});aenc.configure(a);}
        window.addFrame=async(b64,k)=>{const bin=Uint8Array.from(atob(b64),c=>c.charCodeAt(0));const bmp=await createImageBitmap(new Blob([bin],{type:'image/jpeg'}));
          const f=new VideoFrame(bmp,{timestamp:Math.round(k*1e6/${FPS}),duration:Math.round(1e6/${FPS})});venc.encode(f,{keyFrame:k%${FPS * 2}===0});f.close();bmp.close();
          while(venc.encodeQueueSize>8)await new Promise(r=>setTimeout(r,5));return window.err||'';};
        return codec+(aOk?' + aac':' sans audio');
      }
    }
    return 'aucun codec';
  })()`)
  console.log('encodeur :', config)
  if (config === 'aucun codec') throw new Error('H.264 indisponible')

  await cdp('Emulation.setDeviceMetricsOverride', { width: 1080, height: 1920, deviceScaleFactor: 1, mobile: false })
  await js(`(()=>{const st=document.createElement('style');st.textContent='#stage{position:fixed!important;left:0!important;top:0!important;width:1080px!important;z-index:99}';document.head.append(st);scrollTo(0,0);return 1})()`)
  await js('new Promise(r=>setTimeout(r,300))')
  const stage = await js(`(()=>{const r=document.getElementById('stage').getBoundingClientRect();return {x:r.x,y:r.y,width:r.width,height:r.height}})()`)
  console.log('réel :', stage.width + 'x' + stage.height)
  const n = Math.ceil(TOTAL * FPS)
  for (let k = 0; k < n; k++) {
    await js(`frameAt(${k / FPS})`)
    const { data } = await cdp('Page.captureScreenshot', { format: 'jpeg', quality: 94, clip: { ...stage, scale: 1 } })
    if (k % 15 === 0) fs.writeFileSync(path.join(DIR, 'frames', `f${String(k).padStart(4, '0')}.jpg`), Buffer.from(data, 'base64'))
    const e = await js(`addFrame(${JSON.stringify(data)},${k})`)
    if (e) throw new Error(e)
    if (k % 90 === 0) console.log(`image ${k}/${n}`)
  }

  if (config.includes('aac')) {
    const pas = SR
    for (let o = 0; o < pcm.length; o += pas) {
      const bloc = pcm.subarray(o, Math.min(pcm.length, o + pas))
      const b64 = Buffer.from(bloc.buffer, bloc.byteOffset, bloc.byteLength).toString('base64')
      await js(`(()=>{const bin=Uint8Array.from(atob("${b64}"),c=>c.charCodeAt(0));const d=new AudioData({format:'s16',sampleRate:${SR},numberOfFrames:${bloc.length},numberOfChannels:1,timestamp:${Math.round((o / SR) * 1e6)},data:bin});aenc.encode(d);d.close();})()`)
    }
  }
  const b64 = await js(`(async()=>{await venc.flush();if(window.aenc)await aenc.flush();muxer.finalize();const u=new Uint8Array(muxer.target.buffer);let s='';for(let i=0;i<u.length;i+=32768)s+=String.fromCharCode(...u.subarray(i,i+32768));return btoa(s);})()`)
  const mp4 = Buffer.from(b64, 'base64')
  fs.writeFileSync(path.join(OUT, 'reel.mp4'), mp4)
  console.log('reel.mp4 :', (mp4.length / 1e6).toFixed(1), 'Mo,', TOTAL.toFixed(1), 's')
} finally {
  ws.close()
  edge.kill()
}
