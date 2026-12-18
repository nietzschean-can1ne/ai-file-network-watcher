/**
 * Generates a 1024x1024 PNG icon for AI File and Network Watcher.
 * Pure Node.js — no dependencies. Uses raw PNG encoding.
 *
 * Run: node scripts/gen-icon.mjs
 */

import { createWriteStream } from "fs";
import { createDeflate } from "zlib";
import { join, dirname } from "path";
import { fileURLToPath } from "url";
import { mkdirSync } from "fs";

const __dirname = dirname(fileURLToPath(import.meta.url));
const OUT = join(__dirname, "../src-tauri/icons/icon.png");
mkdirSync(join(__dirname, "../src-tauri/icons"), { recursive: true });

const W = 1024, H = 1024;
const pixels = new Uint8Array(W * H * 4); // RGBA

// --- helpers ---
function setPixel(x, y, r, g, b, a = 255) {
  if (x < 0 || y < 0 || x >= W || y >= H) return;
  const i = (y * W + x) * 4;
  // Alpha blend over existing
  const srcA = a / 255;
  const dstA = pixels[i + 3] / 255;
  const outA = srcA + dstA * (1 - srcA);
  if (outA === 0) return;
  pixels[i]     = (r * srcA + pixels[i]     * dstA * (1 - srcA)) / outA;
  pixels[i + 1] = (g * srcA + pixels[i + 1] * dstA * (1 - srcA)) / outA;
  pixels[i + 2] = (b * srcA + pixels[i + 2] * dstA * (1 - srcA)) / outA;
  pixels[i + 3] = outA * 255;
}

function lerp(a, b, t) { return a + (b - a) * t; }

function drawCircleOutline(cx, cy, r, lineWidth, R, G, B, A = 255) {
  for (let angle = 0; angle < Math.PI * 2; angle += 0.0005) {
    for (let dr = -lineWidth / 2; dr <= lineWidth / 2; dr += 0.5) {
      const x = Math.round(cx + (r + dr) * Math.cos(angle));
      const y = Math.round(cy + (r + dr) * Math.sin(angle));
      setPixel(x, y, R, G, B, A);
    }
  }
}

function drawFilledCircle(cx, cy, r, R, G, B, A = 255) {
  for (let dy = -r; dy <= r; dy++) {
    for (let dx = -r; dx <= r; dx++) {
      const dist = Math.sqrt(dx * dx + dy * dy);
      if (dist <= r) {
        const alpha = dist > r - 1.5 ? (r - dist) / 1.5 : 1;
        setPixel(cx + dx, cy + dy, R, G, B, Math.round(A * alpha));
      }
    }
  }
}

function drawLine(x0, y0, x1, y1, lw, R, G, B, A = 255) {
  const dx = x1 - x0, dy = y1 - y0;
  const len = Math.sqrt(dx * dx + dy * dy);
  const steps = Math.ceil(len * 2);
  for (let i = 0; i <= steps; i++) {
    const t = i / steps;
    const x = Math.round(x0 + dx * t);
    const y = Math.round(y0 + dy * t);
    for (let ky = -Math.floor(lw / 2); ky <= Math.floor(lw / 2); ky++) {
      for (let kx = -Math.floor(lw / 2); kx <= Math.floor(lw / 2); kx++) {
        setPixel(x + kx, y + ky, R, G, B, A);
      }
    }
  }
}

function drawEllipseOutline(cx, cy, rx, ry, lw, R, G, B, A = 255) {
  for (let angle = 0; angle < Math.PI * 2; angle += 0.0004) {
    for (let dr = -lw / 2; dr <= lw / 2; dr += 0.5) {
      const scale = 1 + dr / Math.max(rx, ry);
      const x = Math.round(cx + rx * scale * Math.cos(angle));
      const y = Math.round(cy + ry * scale * Math.sin(angle));
      setPixel(x, y, R, G, B, A);
    }
  }
}

function drawRect(x, y, w, h, R, G, B, A = 255) {
  for (let dy = 0; dy < h; dy++) {
    for (let dx = 0; dx < w; dx++) {
      setPixel(x + dx, y + dy, R, G, B, A);
    }
  }
}

function drawRectOutline(x, y, w, h, lw, R, G, B, A = 255) {
  for (let i = 0; i < lw; i++) {
    drawLine(x + i, y + i, x + w - i, y + i, 1, R, G, B, A);
    drawLine(x + i, y + h - i, x + w - i, y + h - i, 1, R, G, B, A);
    drawLine(x + i, y + i, x + i, y + h - i, 1, R, G, B, A);
    drawLine(x + w - i, y + i, x + w - i, y + h - i, 1, R, G, B, A);
  }
}

// --- render ---
const CX = W / 2, CY = H / 2;

// Background: radial gradient dark
for (let y = 0; y < H; y++) {
  for (let x = 0; x < W; x++) {
    const dx = x - CX, dy = y - CY;
    const dist = Math.sqrt(dx * dx + dy * dy);
    // Only inside circle
    if (dist > 510) continue;
    const t = Math.min(dist / 500, 1);
    const bgR = Math.round(lerp(26, 15, t));
    const bgG = Math.round(lerp(29, 17, t));
    const bgB = Math.round(lerp(39, 23, t));
    setPixel(x, y, bgR, bgG, bgB, 255);
  }
}

// Mask to circle
for (let y = 0; y < H; y++) {
  for (let x = 0; x < W; x++) {
    const dx = x - CX, dy = y - CY;
    const dist = Math.sqrt(dx * dx + dy * dy);
    if (dist > 510) {
      const i = (y * W + x) * 4;
      pixels[i + 3] = 0;
    }
  }
}

// Outer pulse rings
drawCircleOutline(CX, CY, 420, 3, 124, 106, 247, 38);
drawCircleOutline(CX, CY, 370, 2, 124, 106, 247, 51);

// Main orbit ring
drawCircleOutline(CX, CY, 310, 10, 144, 128, 255, 230);

// Glow behind orbit ring
drawCircleOutline(CX, CY, 310, 28, 124, 106, 247, 40);

// Orbit nodes
drawFilledCircle(CX, CY - 310, 22, 124, 106, 247, 255);  // top
drawFilledCircle(CX, CY - 310, 36, 124, 106, 247, 50);   // top glow

const orbitR = 310;
// right-bottom
const ang1 = Math.PI / 3;
drawFilledCircle(
  Math.round(CX + orbitR * Math.sin(ang1)),
  Math.round(CY + orbitR * Math.cos(ang1)),
  16, 144, 128, 255, 217
);
// left-bottom
drawFilledCircle(
  Math.round(CX - orbitR * Math.sin(ang1)),
  Math.round(CY + orbitR * Math.cos(ang1)),
  16, 144, 128, 255, 217
);
// right-top
const ang2 = Math.PI / 6;
drawFilledCircle(
  Math.round(CX + orbitR * Math.sin(ang2 + Math.PI)),
  Math.round(CY + orbitR * Math.cos(ang2 + Math.PI)),
  10, 124, 106, 247, 128
);
// left-top
drawFilledCircle(
  Math.round(CX - orbitR * Math.sin(ang2 + Math.PI)),
  Math.round(CY + orbitR * Math.cos(ang2 + Math.PI)),
  10, 124, 106, 247, 128
);

// Eye background (ellipse fill)
for (let dy = -130; dy <= 130; dy++) {
  for (let dx = -190; dx <= 190; dx++) {
    const ex = dx / 190, ey = dy / 130;
    if (ex * ex + ey * ey <= 1) {
      const dist = Math.sqrt(ex * ex + ey * ey);
      setPixel(CX + dx, CY + dy, 26, 29, 39, 255);
    }
  }
}

// Eye outline (ellipse)
drawEllipseOutline(CX, CY, 185, 122, 9, 144, 128, 255, 230);
// Glow
drawEllipseOutline(CX, CY, 185, 122, 24, 124, 106, 247, 50);

// Scan lines inside eye
drawLine(CX - 160, CY, CX + 160, CY, 2, 124, 106, 247, 76);
drawLine(CX - 140, CY - 36, CX + 140, CY - 36, 1, 124, 106, 247, 51);
drawLine(CX - 140, CY + 36, CX + 140, CY + 36, 1, 124, 106, 247, 51);

// Iris (filled circle with gradient feel)
for (let dy = -82; dy <= 82; dy++) {
  for (let dx = -82; dx <= 82; dx++) {
    const dist = Math.sqrt(dx * dx + dy * dy);
    if (dist <= 82) {
      const t = dist / 82;
      const iR = Math.round(lerp(167, 124, t));
      const iG = Math.round(lerp(139, 106, t));
      const iB = Math.round(lerp(252, 247, t));
      const alpha = dist > 80 ? (82 - dist) / 2 : 1;
      setPixel(CX + dx, CY + dy, iR, iG, iB, Math.round(242 * alpha));
    }
  }
}

// Iris glow
for (let dy = -100; dy <= 100; dy++) {
  for (let dx = -100; dx <= 100; dx++) {
    const dist = Math.sqrt(dx * dx + dy * dy);
    if (dist > 82 && dist <= 100) {
      const t = (dist - 82) / 18;
      setPixel(CX + dx, CY + dy, 124, 106, 247, Math.round(60 * (1 - t)));
    }
  }
}

// Pupil
drawFilledCircle(CX, CY, 40, 15, 17, 23, 255);

// Pupil highlight
drawFilledCircle(CX + 16, CY - 14, 12, 255, 255, 255, 64);
drawFilledCircle(CX + 16, CY - 14, 6, 255, 255, 255, 100);

// Small icon: file (top-right of orbit)
{
  const ix = Math.round(CX + orbitR * 0.72);
  const iy = Math.round(CY - orbitR * 0.60);
  const fw = 42, fh = 52;
  const fx = ix - fw / 2, fy = iy - fh / 2;
  // body
  drawRect(fx, fy, fw, fh, 34, 38, 58, 230);
  drawRectOutline(fx, fy, fw, fh, 3, 124, 106, 247, 200);
  // dog-ear
  const earSize = 13;
  drawLine(fx + fw - earSize, fy, fx + fw, fy + earSize, 3, 124, 106, 247, 200);
  // lines
  drawLine(fx + 8, fy + 22, fx + fw - 8, fy + 22, 3, 124, 106, 247, 128);
  drawLine(fx + 8, fy + 32, fx + fw - 8, fy + 32, 3, 124, 106, 247, 128);
  drawLine(fx + 8, fy + 42, fx + fw / 2, fy + 42, 3, 124, 106, 247, 128);
}

// Small icon: folder (bottom of orbit)
{
  const ix = CX;
  const iy = Math.round(CY + orbitR);
  const fw = 60, fh = 42;
  const fx = ix - fw / 2, fy = iy - fh / 2;
  drawRect(fx, fy, fw, fh, 34, 38, 58, 230);
  drawRectOutline(fx, fy, fw, fh, 3, 124, 106, 247, 200);
  // tab on top-left
  drawRect(fx, fy - 14, 28, 16, 34, 38, 58, 230);
  drawRectOutline(fx, fy - 14, 28, 16, 3, 124, 106, 247, 200);
}

// Small icon: activity chart (top-left)
{
  const ix = Math.round(CX - orbitR * 0.72);
  const iy = Math.round(CY - orbitR * 0.60);
  const sz = 48;
  const fx = ix - sz / 2, fy = iy - sz / 2;
  drawRect(fx, fy, sz, sz, 34, 38, 58, 230);
  drawRectOutline(fx, fy, sz, sz, 3, 124, 106, 247, 200);
  // mini waveform
  const pts = [
    [fx + 6, fy + 28],
    [fx + 14, fy + 14],
    [fx + 22, fy + 32],
    [fx + 30, fy + 10],
    [fx + 38, fy + 22],
    [fx + 42, fy + 18],
  ];
  for (let i = 0; i < pts.length - 1; i++) {
    drawLine(pts[i][0], pts[i][1], pts[i + 1][0], pts[i + 1][1], 3, 144, 128, 255, 220);
  }
}

// --- PNG encode ---
function crc32(buf) {
  let crc = 0xFFFFFFFF;
  const table = new Uint32Array(256);
  for (let i = 0; i < 256; i++) {
    let c = i;
    for (let j = 0; j < 8; j++) c = (c & 1) ? 0xEDB88320 ^ (c >>> 1) : c >>> 1;
    table[i] = c;
  }
  for (const byte of buf) crc = table[(crc ^ byte) & 0xFF] ^ (crc >>> 8);
  return (crc ^ 0xFFFFFFFF) >>> 0;
}

function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const typeBytes = Buffer.from(type, "ascii");
  const crcInput = Buffer.concat([typeBytes, data]);
  const crcVal = Buffer.alloc(4);
  crcVal.writeUInt32BE(crc32(crcInput));
  return Buffer.concat([len, typeBytes, data, crcVal]);
}

// IHDR
const ihdr = Buffer.alloc(13);
ihdr.writeUInt32BE(W, 0);
ihdr.writeUInt32BE(H, 4);
ihdr[8] = 8;  // bit depth
ihdr[9] = 2;  // color type: RGB (we'll convert RGBA→RGB, handle alpha via pre-mult)
ihdr[9] = 6;  // color type: RGBA
ihdr[10] = 0; // compression
ihdr[11] = 0; // filter
ihdr[12] = 0; // interlace

// IDAT: filter + compress
const rawRows = [];
for (let y = 0; y < H; y++) {
  const row = Buffer.alloc(W * 4 + 1);
  row[0] = 0; // filter None
  for (let x = 0; x < W; x++) {
    const src = (y * W + x) * 4;
    row[1 + x * 4]     = pixels[src];
    row[1 + x * 4 + 1] = pixels[src + 1];
    row[1 + x * 4 + 2] = pixels[src + 2];
    row[1 + x * 4 + 3] = pixels[src + 3];
  }
  rawRows.push(row);
}
const rawData = Buffer.concat(rawRows);

import { deflateSync } from "zlib";
const compressed = deflateSync(rawData, { level: 6 });

const pngBuf = Buffer.concat([
  Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), // PNG signature
  chunk("IHDR", ihdr),
  chunk("IDAT", compressed),
  chunk("IEND", Buffer.alloc(0)),
]);

import { writeFileSync } from "fs";
writeFileSync(OUT, pngBuf);
console.log(`Icon written to ${OUT} (${Math.round(pngBuf.length / 1024)} KB)`);
