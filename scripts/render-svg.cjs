// Renders SVG files to PNG with Chromium. Usage: node render-svg.cjs out.png size file.svg [file2.svg ...] [--mask circle|squircle]
// SPDX-License-Identifier: GPL-3.0-or-later
// Rasterises SVG files with Chromium (Playwright). Used by generate-icons.sh.
const {chromium}=require('playwright');const fs=require('fs');
(async()=>{const [out,size,...rest]=process.argv.slice(2);let mask='';const files=[];
for(let i=0;i<rest.length;i++){if(rest[i]==='--mask')mask=rest[++i];else files.push(rest[i]);}
const imgs=files.map(f=>`<img src="data:image/svg+xml;base64,${fs.readFileSync(f).toString('base64')}" style="position:absolute;inset:0;width:100%;height:100%">`).join('');
const clip=mask==='circle'?'border-radius:50%;overflow:hidden;':mask==='squircle'?'border-radius:22.5%;overflow:hidden;':'';
const b=await chromium.launch();const p=await b.newPage({viewport:{width:+size,height:+size}});
await p.setContent(`<html><body style="margin:0;background:transparent"><div style="position:relative;width:${size}px;height:${size}px;${clip}">${imgs}</div></body></html>`);
await p.screenshot({path:out,omitBackground:true});await b.close();})();
