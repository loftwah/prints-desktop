//! Portable review copies. The browser and Studio read the same shot list.
use base64::{Engine as _, engine::general_purpose::STANDARD};
use image::{ImageReader, codecs::jpeg::JpegEncoder};
use std::io::Cursor;

pub(crate) struct Shot<'a> {
    pub bytes: &'a [u8],
    pub seconds: u32,
    pub direction: &'a str,
}

fn preview(bytes: &[u8]) -> Result<String, &'static str> {
    const ERROR: &str = "One preview could not be made. Check the source image and try again.";
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| ERROR)?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(192 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|_| ERROR)?;
    use image::ImageDecoder;
    let (w, h) = decoder.dimensions();
    if w == 0 || h == 0 || u64::from(w) * u64::from(h) > 16_000_000 {
        return Err(ERROR);
    }
    let orientation = decoder.orientation().ok();
    let mut image = image::DynamicImage::from_decoder(decoder).map_err(|_| ERROR)?;
    if let Some(o) = orientation {
        image.apply_orientation(o);
    }
    let scaled = if w.max(h) > 1280 {
        image.thumbnail(1280, 1280)
    } else {
        image
    };
    // Composite transparent pixels instead of revealing their hidden RGB values.
    let mut rgb = scaled.to_rgb8();
    if scaled.color().has_alpha() {
        for (out, pixel) in rgb.pixels_mut().zip(scaled.to_rgba8().pixels()) {
            let alpha = u32::from(pixel[3]);
            for c in 0..3 {
                out[c] = ((u32::from(pixel[c]) * alpha + 24 * (255 - alpha) + 127) / 255) as u8;
            }
        }
    }
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, 86)
        .encode_image(&rgb)
        .map_err(|_| ERROR)?;
    if jpeg.len() > 2 * 1024 * 1024 {
        return Err(ERROR);
    }
    Ok(format!("data:image/jpeg;base64,{}", STANDARD.encode(jpeg)))
}

pub(crate) fn encode(shots: &[Shot<'_>]) -> Result<Vec<u8>, &'static str> {
    if !(1..=12).contains(&shots.len()) {
        return Err("Choose between 1 and 12 shots.");
    }
    let mut records = Vec::with_capacity(shots.len());
    for shot in shots {
        if !(1..=30).contains(&shot.seconds) || shot.direction.chars().count() > 2000 {
            return Err("Use 1 to 30 seconds and up to 2,000 characters per shot.");
        }
        records.push(serde_json::json!({"seconds":shot.seconds,"direction":shot.direction,"image":preview(shot.bytes)?}));
    }
    let data = serde_json::json!({"format":"prints-board/1","shots":records})
        .to_string()
        .replace('<', "\\u003c");
    let mut nonce = [0u8; 16];
    getrandom::fill(&mut nonce).map_err(|_| "Could not prepare this board. Try again.")?;
    let html = PAGE
        .replace("@NONCE@", &STANDARD.encode(nonce))
        .replacen("@DATA@", &data, 1);
    Ok(html.into_bytes())
}

const PAGE: &str = r###"<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data: blob:; script-src 'nonce-@NONCE@'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Storyboard · Prints Desktop</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#16141b;color:#faf9fc;font:16px/1.4 system-ui,sans-serif;color-scheme:dark;--accent:#ff975b;--dim:#c4bdce}
main{max-width:1440px;margin:auto;padding:clamp(14px,3vw,48px)}
header,.row,nav{display:flex;align-items:center;gap:9px;flex-wrap:wrap}header{justify-content:space-between;margin-bottom:22px}
h1,h2,p{margin:0}h1{font-size:clamp(24px,3vw,40px);letter-spacing:-.05em}h2{font-size:20px}
small,time,#clock,#number{font:600 13px ui-monospace,monospace;color:var(--dim)}
small,#number{color:var(--accent);letter-spacing:.09em}
button,select,textarea{border:1px solid #514959;border-radius:10px;background:#2b2634;color:inherit;padding:10px 14px;min-height:44px;font:600 14px system-ui;cursor:pointer}
button:hover{background:#403749}button:disabled{opacity:.55;cursor:default}:focus-visible{outline:3px solid #8ee7ff;outline-offset:3px}
#play{background:var(--accent);color:#211423;min-width:78px;border:0}
section{display:grid;grid-template-columns:minmax(0,1fr) minmax(290px,29%);gap:20px}
#frame{width:100%;height:clamp(340px,56vh,760px);object-fit:contain;background:#09080c;border-radius:15px;display:block}
nav{margin-top:12px}#clock{margin-left:auto;font-variant-numeric:tabular-nums}
#meter{display:block;width:100%;height:24px;accent-color:var(--accent);margin:4px 0 0;cursor:pointer}#prev,#next{min-width:44px}#tools button{flex:1;padding:8px;font-size:13px}
aside{background:#211e28;padding:20px;display:flex;flex-direction:column;gap:14px;border-radius:15px}
aside .row{justify-content:space-between}textarea{display:block;width:100%;resize:vertical;cursor:text;min-height:110px;flex:1;font:16px/1.5 system-ui;background:#15131a}
p{font-size:14px;color:var(--dim)}#message{color:var(--accent);min-height:22px}
#sheet{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(135px,45%),1fr));gap:10px;margin-top:12px}
#sheet button{padding:6px;min-width:0;text-align:left;border:2px solid transparent}
#sheet img{width:100%;height:105px;object-fit:contain;background:#100e14;border-radius:6px;display:block;margin-bottom:6px}
#sheet [aria-current=true]{border-color:var(--accent);color:var(--accent)}
#feedback{font-size:13px}#sheet time{float:right}#fallback{width:100%}
@media(max-width:780px){section{grid-template-columns:1fr}#frame{height:40svh}aside{padding:14px;gap:9px}nav{gap:6px}nav button{padding:8px}#clock{font-size:12px}header{margin-bottom:14px}}
@media print{header .row,section,footer,#message{display:none}body{background:white;color:black}#sheet{display:block}#sheet button{display:block;color:black;background:white;break-inside:avoid;width:100%;margin:8px 0}#sheet button:after{content:attr(data-note);display:block;white-space:pre-wrap}#sheet time{color:black}}
</style></head>
<body><main>
<header><div><small>PRINTS DESKTOP</small><h1>Storyboard</h1></div>
<div class="row"><button id="list">Copy shot list</button><button id="json">Save JSON</button><button id="save">Save a copy</button></div></header>
<section><div><img id="frame" alt=""><input id="meter" type="range" min="0" step="0.01" value="0" aria-label="Seek through shots">
<nav aria-label="Playback"><button id="prev" aria-label="Previous shot">←</button><button id="play">Play</button><button id="next" aria-label="Next shot">→</button><span id="clock"></span></nav></div>
<aside><div class="row"><strong id="number"></strong><select id="duration" aria-label="Shot duration"></select></div>
<div class="row" id="tools"><button id="earlier">Move earlier</button><button id="later">Move later</button></div>
<button id="replace" aria-describedby="feedback">Replace image</button>
<input type="file" id="file" accept="image/jpeg,image/png,image/webp" hidden>
<p id="feedback" role="status">Choose a JPEG, PNG or WebP up to 16 MiB and 16 megapixels. Only the preview goes into the next copy.</p>
<label for="note">Direction</label><textarea id="note" placeholder="What changes in this shot?"></textarea>
<div class="row"><button id="copy">Copy direction</button><button id="asset">Save preview</button></div>
<p>Paste the direction into web Prints. Use the JPEG preview as a reference.</p>
<p>Edits stay in this tab. Save a copy to keep the board or save JSON for Media Studio.</p>
</aside></section>
<p id="message" role="status"></p><textarea hidden id="fallback" readonly aria-label="Select and copy this text" style="display:none"></textarea>
<div class="row"><h2>Shot list</h2><span id="total"></span></div>
<div id="sheet"></div>
<footer style="margin-top:24px"><h2>Try the sequence in web Prints</h2>
<p style="margin:8px 0 12px">Save one sheet of numbered frames and add it as the first image reference in Seedance 2.5. Paste the video prompt and check the settings and cost in Prints. Nothing uploads from this page.</p>
<div class="row"><button id="contact">Save reference sheet</button><button id="prompt">Copy video prompt</button><p id="limits" role="status"></p></div>
</footer></main>
<script type="application/json" id="prints-board">@DATA@</script>
<script nonce="@NONCE@">
'use strict';
const $=id=>document.getElementById(id), board=JSON.parse($('prints-board').textContent), shots=board.shots;
const pristine=document.documentElement.cloneNode(true);
pristine.querySelector('script[nonce]').setAttribute('nonce',document.currentScript.nonce);
const pad=n=>String(n).padStart(2,'0'), time=n=>Math.floor(n/60)+':'+pad(Math.floor(n%60));
const start=i=>shots.slice(0,i).reduce((n,s)=>n+s.seconds,0);
let current=0,elapsed=0,origin=0,running=false;
for(let n=1;n<=30;n++)$('duration').add(new Option(n+' s',n));
const cards=shots.map((shot,i)=>{
 const b=document.createElement('button'),im=new Image(),label=document.createElement('span'),t=document.createElement('time');
 im.src=shot.image;im.alt='';b.append(im,label,t);b.onclick=()=>jump(i);$('sheet').append(b);return b;
});
function refresh(){
 cards.forEach((b,i)=>{
 b.children[1].textContent=pad(i+1)+' · '+shots[i].seconds+'s';b.children[2].textContent=time(start(i));
 b.setAttribute('aria-current',String(i===current));b.dataset.note=shots[i].direction;
 });
 $('total').textContent=shots.length+' shot'+(shots.length===1?'':'s')+' · '+time(start(shots.length));
 const duration=start(shots.length);
 $('limits').textContent=duration<4||duration>30?'Seedance 2.5 accepts 4 to 30 seconds. Adjust the timing for one clip.':'Set the clip to '+duration+' seconds.';
 $('number').textContent='SHOT '+pad(current+1)+' / '+pad(shots.length);
 $('note').value=shots[current].direction;$('duration').value=shots[current].seconds;
 $('frame').src=shots[current].image;$('frame').alt='Shot '+(current+1);
 $('earlier').disabled=$('prev').disabled=current===0;$('later').disabled=$('next').disabled=current===shots.length-1;
 $('copy').disabled=!$('note').value.trim();clock();
}
function clock(){
 const total=start(shots.length);$('meter').max=total;$('meter').value=elapsed;
 $('meter').setAttribute('aria-valuetext',time(elapsed)+' of '+time(total));
 $('clock').textContent=time(elapsed)+' / '+time(total);
}
let animation;
function pause(){running=false;cancelAnimationFrame(animation);$('play').textContent='Play'}
function jump(i){pause();current=Math.max(0,Math.min(i,shots.length-1));elapsed=start(current);refresh()}
function tick(){
 elapsed=Math.min(start(shots.length),(performance.now()-origin)/1000);
 while(current+1<shots.length&&elapsed>=start(current+1)){current++;refresh()}
 clock();if(elapsed>=start(shots.length)){pause();$('play').textContent='Replay'}else animation=requestAnimationFrame(tick);
}
$('play').onclick=()=>{
 if(running){pause();return}if(elapsed>=start(shots.length))jump(0);
 origin=performance.now()-elapsed*1000;running=true;$('play').textContent='Pause';tick();
};
$('prev').onclick=()=>jump(current-1);$('next').onclick=()=>jump(current+1);
$('meter').oninput=()=>{
 pause();elapsed=Number($('meter').value);current=0;
 while(current+1<shots.length&&elapsed>=start(current+1))current++;
 refresh();
};
function move(delta){
 const index=current+delta;
 if(index<0||index>=shots.length)return;
 [shots[index],shots[current]]=[shots[current],shots[index]];
 cards[index].children[0].src=shots[index].image;cards[current].children[0].src=shots[current].image;
 jump(index);
}
$('earlier').onclick=()=>move(-1);$('later').onclick=()=>move(1);
// Reject disguised files and oversized headers before asking the browser to decode.
function dimensions(bytes){
 const v=new DataView(bytes), u16=i=>v.getUint16(i),u24=i=>v.getUint16(i,true)+65536*v.getUint8(i+2);
 if(v.getUint32(0)===0x89504e47&&v.getUint32(4)===0x0d0a1a0a&&v.getUint32(12)===0x49484452)
  return [v.getUint32(16),v.getUint32(20)];
 if(v.getUint32(0)===0x52494646&&v.getUint32(8)===0x57454250){
  switch(v.getUint32(12)){
   case 0x56503858:return [1+u24(24),1+u24(27)];
   case 0x56503820:return [v.getUint16(26,true)&16383,v.getUint16(28,true)&16383];
   case 0x5650384c:{
    const packed=v.getUint32(21,true);
    return [1+(packed&16383),1+((packed>>>14)&16383)];
   }
  }
 }
 if(u16(0)===0xffd8){
  let i=2;
  while(i<v.byteLength&&v.getUint8(i++)===255){
   while(v.getUint8(i)===255)i++;
   const tag=v.getUint8(i++),len=u16(i);
   if(len<2||tag===0xda||tag===0xd9)break;
   if([0xc0,0xc1,0xc2].includes(tag))return [u16(i+5),u16(i+3)];
   i+=len;
  }
 }
 throw Error();
}
function fits(w,h){return w>0&&h>0&&w<=8192&&h<=8192&&w*h<=16000000}
$('replace').onclick=()=>{pause();$('file').click()};
$('file').onchange=async()=>{
 const file=$('file').files[0],shot=shots[current],feedback=$('feedback');
 $('file').value='';
 if(!file)return;
 if(!['image/jpeg','image/png','image/webp'].includes(file.type)||!file.size||file.size>16*1024*1024){
  feedback.textContent='Choose a JPEG, PNG or WebP up to 16 MiB.';return;
 }
 let url;
 try{
  $('replace').disabled=$('save').disabled=$('json').disabled=true;
  feedback.textContent='Preparing the preview…';
  if(!fits(...dimensions(await file.arrayBuffer()))){
   feedback.textContent='Choose an image up to 16 megapixels and 8,192 pixels on each side.';return;
  }
  const image=new Image();
  url=URL.createObjectURL(file);image.src=url;await image.decode();
  const w=image.naturalWidth,h=image.naturalHeight;
  if(!fits(w,h))throw Error();
  const scale=Math.min(1,1280/Math.max(w,h)),canvas=document.createElement('canvas');
  canvas.width=Math.max(1,Math.round(w*scale));canvas.height=Math.max(1,Math.round(h*scale));
  const ctx=canvas.getContext('2d');
  ctx.fillStyle='#181818';ctx.fillRect(0,0,canvas.width,canvas.height);
  ctx.drawImage(image,0,0,canvas.width,canvas.height);
  const preview=canvas.toDataURL('image/jpeg',0.86);
  const prefix='data:image/jpeg;base64,';
  if(!preview.startsWith(prefix)||preview.length-prefix.length>4*Math.ceil(2*1024*1024/3))throw Error();
  const index=shots.indexOf(shot);
  shot.image=preview;cards[index].children[0].src=preview;
  if(index===current)$('frame').src=preview;
  feedback.textContent='Shot '+pad(index+1)+' updated. Save a copy to keep the change.';
 }catch{
  feedback.textContent='The image could not be opened. The previous preview is unchanged.';
 }finally{
  if(url)URL.revokeObjectURL(url);
  $('replace').disabled=$('save').disabled=$('json').disabled=false;
 }
};
$('asset').onclick=()=>{
 const a=document.createElement('a');a.href=shots[current].image;a.download='shot-'+pad(current+1)+'.jpg';
 document.body.append(a);a.click();a.remove();
};
$('duration').onchange=()=>{shots[current].seconds=Number($('duration').value);jump(current)};
$('note').onfocus=pause;
$('note').oninput=()=>{
 const n=$('note');if(Array.from(n.value).length>2000){n.value=Array.from(n.value).slice(0,2000).join('');$('message').textContent='Each direction can have up to 2,000 characters.'}
 shots[current].direction=n.value;cards[current].dataset.note=n.value;$('copy').disabled=!n.value.trim();
};
document.addEventListener('keydown',e=>{
 if(e.altKey||e.metaKey||e.ctrlKey||e.target.matches('textarea,select,input'))return;
 if(e.key==='ArrowRight')jump(current+1);else if(e.key==='ArrowLeft')jump(current-1);
 else if(e.code==='Space'&&!e.target.matches('button'))$('play').click();else return;
 e.preventDefault();
});
async function copy(text){
 const box=$('fallback');box.style.display='none';
 try{await navigator.clipboard.writeText(text);$('message').textContent='Copied.'}
 catch{box.hidden=false;box.style.display='block';box.value=text;box.focus();box.select();$('message').textContent='Copy the selected text.'}
}
$('copy').onclick=()=>copy(shots[current].direction);
$('list').onclick=()=>copy(shots.map((s,i)=>pad(i+1)+'  '+time(start(i))+' – '+time(start(i+1))+'  '+s.direction).join('\n'));
$('prompt').onclick=()=>copy('Make a '+start(shots.length)+'-second video. Use the numbered frames in @image1 as visual references in reading order. Show each scene full screen without the grid, numbers or timecodes.\n'+shots.map((s,i)=>time(start(i))+' to '+time(start(i+1))+' · Frame '+pad(i+1)+'. '+s.direction).join('\n'));
$('contact').onclick=async()=>{
 pause();
 const frames=shots.map(s=>({...s})),columns=Math.min(frames.length,3);
 const sheet=document.createElement('canvas');
 sheet.width=columns*640;sheet.height=Math.ceil(frames.length/columns)*560;
 const ctx=sheet.getContext('2d');
 ctx.fillStyle='#16141b';ctx.fillRect(0,0,sheet.width,sheet.height);
 ctx.fillStyle='#ffac86';ctx.font='bold 24px monospace';
 let at=0;
 try{
  for(const [i,s] of frames.entries()){
   const image=new Image();image.src=s.image;await image.decode();
   const ratio=Math.min(608/image.naturalWidth,480/image.naturalHeight);
   const w=image.naturalWidth*ratio,h=image.naturalHeight*ratio;
   const x=(i%columns)*640,y=Math.floor(i/columns)*560;
   ctx.drawImage(image,x+(640-w)/2,y+256-h/2,w,h);
   ctx.fillText(pad(i+1)+'    '+time(at)+' – '+time(at+s.seconds),x+16,y+535);
   at+=s.seconds;
  }
  sheet.toBlob(blob=>{if(blob)download(blob,'image/jpeg','jpg');else $('limits').textContent='Could not save the sheet.'},'image/jpeg',0.92);
 }catch{$('limits').textContent='A frame could not be read. Replace it and try again.'}
};
function download(data,type,ext){
 const a=document.createElement('a');a.href=URL.createObjectURL(new Blob([data],{type}));a.download='prints-board.'+ext;
 document.body.append(a);a.click();a.remove();setTimeout(()=>URL.revokeObjectURL(a.href),60000);
}
$('json').onclick=()=>download(JSON.stringify(board),'application/json','json');
$('save').onclick=()=>{
 pristine.querySelector('#prints-board').textContent=JSON.stringify(board).replace(/</g,'\\u003c');
 download('<!doctype html>\n'+pristine.outerHTML,'text/html','html');
};
refresh();
</script></body></html>"###;

#[cfg(test)]
mod tests {
    use super::*;
    const JPG: &[u8] = include_bytes!("../assets/salt.jpg");
    #[test]
    fn portable_copy_escapes_script_end_and_reencodes_pixels() {
        let direction = "</script><script>alert(1)</script> & 🚀";
        let html = String::from_utf8(
            encode(&[Shot {
                bytes: JPG,
                seconds: 3,
                direction,
            }])
            .unwrap(),
        )
        .unwrap();
        assert!(!html.contains(direction));
        let data = html
            .split_once("id=\"prints-board\">")
            .unwrap()
            .1
            .split_once("</script>")
            .unwrap()
            .0;
        let json: serde_json::Value = serde_json::from_str(data).unwrap();
        assert_eq!(json["format"], "prints-board/1");
        let shot = &json["shots"][0];
        assert_eq!(shot["direction"], direction);
        let bytes = STANDARD
            .decode(
                shot["image"]
                    .as_str()
                    .unwrap()
                    .strip_prefix("data:image/jpeg;base64,")
                    .unwrap(),
            )
            .unwrap();
        assert_ne!(bytes, JPG);
        let img = image::load_from_memory(&bytes).unwrap();
        assert!(img.width().max(img.height()) <= 1280);
    }

    #[test]
    fn invalid_shots_are_rejected() {
        assert!(encode(&[]).is_err());
        for (bytes, seconds) in [(JPG, 0), (JPG, 31), (&b"bad"[..], 1)] {
            assert!(
                encode(&[Shot {
                    bytes,
                    seconds,
                    direction: ""
                }])
                .is_err()
            );
        }
    }
}
