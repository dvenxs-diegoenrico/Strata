// Temporary: opens the web build in Chrome, presses once and measures what comes out of the speakers.
import { createServer } from "node:http";
import { readFileSync, existsSync } from "node:fs";
import puppeteer from "puppeteer-core";
const root = "dist/strata-web";
const types = { html: "text/html", js: "text/javascript", wasm: "application/wasm" };
const server = createServer((q, r) => {
  const f = root + (q.url === "/" ? "/index.html" : q.url.split("?")[0]);
  if (!existsSync(f)) return r.writeHead(404).end();
  r.writeHead(200, { "content-type": types[f.split(".").pop()] ?? "application/octet-stream" }).end(readFileSync(f));
}).listen(8123);
const browser = await puppeteer.launch({ executablePath: "/usr/bin/google-chrome", headless: "new", protocolTimeout: 600000,
  args: ["--no-sandbox", "--enable-unsafe-webgpu", "--enable-features=Vulkan", "--use-webgpu-adapter=swiftshader", "--window-size=1024,768"] });
const page = await browser.newPage();
page.on("console", (m) => console.log("page:", m.text().slice(0, 300)));
page.on("pageerror", (e) => console.log("error:", String(e).slice(0, 300)));
await page.evaluateOnNewDocument(() => {
  window.made = [];
  const Real = window.AudioContext;
  window.AudioContext = class extends Real {
    constructor(...a) { super(...a); this.meter = this.createAnalyser(); this.meter.fftSize = 8192; window.made.push(this); }
  };
  const connect = AudioNode.prototype.connect;
  AudioNode.prototype.connect = function (to, ...rest) {
    if (to === this.context.destination && this.context.meter) connect.call(this, this.context.meter);
    return connect.call(this, to, ...rest);
  };
});
const heard = () => page.evaluate(() => window.made.map((c) => {
  const x = new Float32Array(c.meter.fftSize); c.meter.getFloatTimeDomainData(x);
  return { state: c.state, at: c.currentTime, loud: Math.sqrt(x.reduce((s, v) => s + v * v, 0) / x.length) };
}));
await page.goto("http://localhost:8123/");
await page.waitForFunction(() => !document.getElementById("aviso"), { timeout: 300000 });
await new Promise((r) => setTimeout(r, 20000));
console.log("before a press:", JSON.stringify(await heard()));
await page.mouse.click(700, 500);
for (let i = 0; i < 6; i++) { await new Promise((r) => setTimeout(r, 4000)); console.log("after:", JSON.stringify(await heard())); }
await page.screenshot({ path: "web.png" });
await browser.close(); server.close(); process.exit(0);
