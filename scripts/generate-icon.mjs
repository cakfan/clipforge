import { createCanvas, loadImage } from "canvas";
import { writeFileSync } from "fs";
import { join } from "path";

const iconDir = join(import.meta.dirname, "..", "src-tauri", "icons");
const sizes = [
  32, 128, 256, 30, 44, 71, 89, 107, 142, 150, 284, 310,
];

function drawIcon(canvas) {
  const ctx = canvas.getContext("2d");
  const s = canvas.width;

  // Dark gradient background
  const bg = ctx.createLinearGradient(0, 0, s, s);
  bg.addColorStop(0, "#18181b");
  bg.addColorStop(1, "#09090b");
  ctx.fillStyle = bg;
  ctx.fillRect(0, 0, s, s);

  const pad = Math.round(s * 0.12);
  const inner = s - pad * 2;

  // Clapperboard top
  const topH = Math.round(inner * 0.25);
  ctx.fillStyle = "#3f3f46";
  ctx.fillRect(pad, pad, inner, topH);

  // Clapperboard bottom
  ctx.fillRect(pad, pad + topH, inner, inner - topH);

  // Diagonal stripes on top
  ctx.strokeStyle = "#ffffff";
  ctx.lineWidth = Math.max(1, Math.round(s * 0.025));
  const lineW = Math.round(inner * 0.15);
  for (let i = 0; i < 4; i++) {
    ctx.beginPath();
    ctx.moveTo(pad + i * lineW, pad);
    ctx.lineTo(pad + i * lineW + lineW * 0.7, pad + topH);
    ctx.stroke();
  }

  // Play triangle
  const triSize = Math.round(inner * 0.15);
  const cx = pad + inner / 2;
  const cy = pad + topH + (inner - topH) / 2;
  ctx.fillStyle = "#60a5fa";
  ctx.beginPath();
  ctx.moveTo(cx - triSize * 0.4, cy - triSize * 0.6);
  ctx.lineTo(cx - triSize * 0.4, cy + triSize * 0.6);
  ctx.lineTo(cx + triSize * 0.6, cy);
  ctx.closePath();
  ctx.fill();

  // Gradient accent line at bottom
  const accent = ctx.createLinearGradient(pad, 0, pad + inner, 0);
  accent.addColorStop(0, "#2563eb");
  accent.addColorStop(1, "#06b6d4");
  ctx.fillStyle = accent;
  ctx.fillRect(pad, s - pad - Math.round(s * 0.02), inner, Math.round(s * 0.02));
}

for (const s of sizes) {
  const canvas = createCanvas(s, s);
  drawIcon(canvas);
  const buf = canvas.toBuffer("image/png");

  let name;
  if (s === 256) {
    name = "icon.png";
  } else if (s === 32) {
    name = "32x32.png";
  } else if (s === 128) {
    name = "128x128.png";
  } else {
    name = `Square${s}x${s}Logo.png`;
  }
  writeFileSync(join(iconDir, name), buf);
  console.log(`Generated ${name} (${s}x${s})`);
}

// 128x128@2x = 256x256
const r2x = createCanvas(256, 256);
drawIcon(r2x);
writeFileSync(join(iconDir, "128x128@2x.png"), r2x.toBuffer("image/png"));
console.log("Generated 128x128@2x.png (256x256)");

// ICO generation (multi-res)
const icoSizes = [16, 32, 48, 64, 128, 256];
const icoBuffers = [];
for (const s of icoSizes) {
  const c = createCanvas(s, s);
  drawIcon(c);
  icoBuffers.push(c.toBuffer("image/png"));
}

function encodeIco(pngBuffers) {
  const headerSize = 6;
  const entrySize = 16;
  const count = pngBuffers.length;
  let offset = headerSize + count * entrySize;
  const parts = [];

  // ICO header
  const hdr = Buffer.alloc(headerSize);
  hdr.writeUInt16LE(0, 0);    // reserved
  hdr.writeUInt16LE(1, 2);    // ICO type
  hdr.writeUInt16LE(count, 4);
  parts.push(hdr);

  for (const buf of pngBuffers) {
    const dim = Math.round(Math.sqrt(buf.readUInt32LE(16))); // sqrt of width*height from PNG IHDR
    const entry = Buffer.alloc(entrySize);
    entry.writeUInt8(dim >= 256 ? 0 : dim, 0);   // width
    entry.writeUInt8(dim >= 256 ? 0 : dim, 1);   // height
    entry.writeUInt8(0, 2);  // palette
    entry.writeUInt8(0, 3);  // reserved
    entry.writeUInt16LE(1, 4);  // planes
    entry.writeUInt16LE(32, 6); // bpp
    entry.writeUInt32LE(buf.length, 8);  // size
    entry.writeUInt32LE(offset, 12);     // offset
    parts.push(entry);
    offset += buf.length;
  }
  parts.push(...pngBuffers);
  return Buffer.concat(parts);
}

writeFileSync(join(iconDir, "icon.ico"), encodeIco(icoBuffers));
console.log("Generated icon.ico");

// Generate icon.icns (just copy icon.png as placeholder; macOS .icns not critical)
console.log("Done! All icons regenerated.");
