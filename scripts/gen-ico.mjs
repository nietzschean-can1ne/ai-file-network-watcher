/**
 * Generates a valid icon.ico from the existing icon.png pixels.
 * Embeds 16x16, 32x32, 48x48, 64x64, 128x128, 256x256 sizes.
 * Pure Node.js — no dependencies.
 */

import { readFileSync, writeFileSync, mkdirSync } from "fs";
import { deflateSync, inflateSync } from "zlib";
import { join, dirname } from "path";
import { fileURLToPath } from "url";

const __dirname = dirname(fileURLToPath(import.meta.url));
const SRC_PNG = join(__dirname, "../src-tauri/icons/icon.png");
const ICO_OUT = join(__dirname, "../src-tauri/icons/icon.ico");
const ICONS_DIR = join(__dirname, "../src-tauri/icons");

// --- minimal PNG decoder (handles our own generated PNG) ---
function parsePng(buf) {
  // skip 8-byte signature
  let pos = 8;
  let width, height, pixels;
  const idatChunks = [];

  while (pos < buf.length) {
    const len = buf.readUInt32BE(pos); pos += 4;
    const type = buf.slice(pos, pos + 4).toString("ascii"); pos += 4;
    const data = buf.slice(pos, pos + len); pos += len;
    pos += 4; // skip CRC

    if (type === "IHDR") {
      width = data.readUInt32BE(0);
      height = data.readUInt32BE(4);
      // bit depth = data[8], color type = data[9] (we know it's 6 = RGBA)
    } else if (type === "IDAT") {
      idatChunks.push(data);
    } else if (type === "IEND") {
      break;
    }
  }

  const compressed = Buffer.concat(idatChunks);
  const raw = inflateSync(compressed);

  // reconstruct RGBA from filtered rows
  const bytesPerPixel = 4;
  const stride = width * bytesPerPixel;
  pixels = new Uint8Array(width * height * 4);

  let rawPos = 0;
  const prevRow = new Uint8Array(stride);

  for (let y = 0; y < height; y++) {
    const filter = raw[rawPos++];
    const row = new Uint8Array(stride);

    for (let x = 0; x < stride; x++) {
      const byte = raw[rawPos++];
      const a = row[x - bytesPerPixel] ?? 0;
      const b = prevRow[x] ?? 0;
      const c = prevRow[x - bytesPerPixel] ?? 0;

      let val;
      switch (filter) {
        case 0: val = byte; break;
        case 1: val = (byte + a) & 0xFF; break;
        case 2: val = (byte + b) & 0xFF; break;
        case 3: val = (byte + Math.floor((a + b) / 2)) & 0xFF; break;
        case 4: val = (byte + paethPredictor(a, b, c)) & 0xFF; break;
        default: val = byte;
      }
      row[x] = val;
    }

    pixels.set(row, y * stride);
    prevRow.set(row);
  }

  return { width, height, pixels };
}

function paethPredictor(a, b, c) {
  const p = a + b - c;
  const pa = Math.abs(p - a);
  const pb = Math.abs(p - b);
  const pc = Math.abs(p - c);
  if (pa <= pb && pa <= pc) return a;
  if (pb <= pc) return b;
  return c;
}

// --- bilinear resize ---
function resize(src, sw, sh, dw, dh) {
  const dst = new Uint8Array(dw * dh * 4);
  for (let y = 0; y < dh; y++) {
    for (let x = 0; x < dw; x++) {
      const srcX = x * (sw - 1) / (dw - 1);
      const srcY = y * (sh - 1) / (dh - 1);
      const x0 = Math.floor(srcX), x1 = Math.min(x0 + 1, sw - 1);
      const y0 = Math.floor(srcY), y1 = Math.min(y0 + 1, sh - 1);
      const fx = srcX - x0, fy = srcY - y0;

      for (let c = 0; c < 4; c++) {
        const tl = src[(y0 * sw + x0) * 4 + c];
        const tr = src[(y0 * sw + x1) * 4 + c];
        const bl = src[(y1 * sw + x0) * 4 + c];
        const br = src[(y1 * sw + x1) * 4 + c];
        dst[(y * dw + x) * 4 + c] = Math.round(
          tl * (1 - fx) * (1 - fy) +
          tr * fx * (1 - fy) +
          bl * (1 - fx) * fy +
          br * fx * fy
        );
      }
    }
  }
  return dst;
}

// --- encode one PNG image (for embedding in ICO) ---
function crc32(buf) {
  const table = new Uint32Array(256);
  for (let i = 0; i < 256; i++) {
    let c = i;
    for (let j = 0; j < 8; j++) c = (c & 1) ? 0xEDB88320 ^ (c >>> 1) : c >>> 1;
    table[i] = c;
  }
  let crc = 0xFFFFFFFF;
  for (const byte of buf) crc = table[(crc ^ byte) & 0xFF] ^ (crc >>> 8);
  return (crc ^ 0xFFFFFFFF) >>> 0;
}

function pngChunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const typeBytes = Buffer.from(type, "ascii");
  const crcInput = Buffer.concat([typeBytes, data]);
  const crcVal = Buffer.alloc(4);
  crcVal.writeUInt32BE(crc32(crcInput));
  return Buffer.concat([len, typeBytes, data, crcVal]);
}

function encodePng(pixels, w, h) {
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0);
  ihdr.writeUInt32BE(h, 4);
  ihdr[8] = 8; ihdr[9] = 6; // RGBA

  const rows = [];
  for (let y = 0; y < h; y++) {
    const row = Buffer.alloc(w * 4 + 1);
    row[0] = 0;
    for (let x = 0; x < w; x++) {
      const s = (y * w + x) * 4;
      row[1 + x * 4]     = pixels[s];
      row[1 + x * 4 + 1] = pixels[s + 1];
      row[1 + x * 4 + 2] = pixels[s + 2];
      row[1 + x * 4 + 3] = pixels[s + 3];
    }
    rows.push(row);
  }
  const compressed = deflateSync(Buffer.concat(rows), { level: 6 });

  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    pngChunk("IHDR", ihdr),
    pngChunk("IDAT", compressed),
    pngChunk("IEND", Buffer.alloc(0)),
  ]);
}

// --- build ICO ---
// ICO format: header + directory entries + image data
// For sizes >= 256 we embed PNG; for smaller sizes embed BMP DIB

function encodeBmpDib(pixels, size) {
  // BITMAPINFOHEADER (40 bytes) + XOR bitmap (BGRA, bottom-up) + AND mask
  const headerSize = 40;
  const rowBytes = size * 4;
  const xorSize = rowBytes * size;
  const maskRowBytes = Math.ceil(size / 8 / 4) * 4; // padded to DWORD
  const andSize = maskRowBytes * size;
  const total = headerSize + xorSize + andSize;

  const buf = Buffer.alloc(total, 0);
  buf.writeUInt32LE(40, 0);           // header size
  buf.writeInt32LE(size, 4);          // width
  buf.writeInt32LE(size * 2, 8);      // height (doubled for XOR+AND)
  buf.writeUInt16LE(1, 12);           // planes
  buf.writeUInt16LE(32, 14);          // bpp
  buf.writeUInt32LE(0, 16);           // compression (none)
  buf.writeUInt32LE(xorSize, 20);     // image size
  buf.writeUInt32LE(0, 24);           // X pixels/meter
  buf.writeUInt32LE(0, 28);           // Y pixels/meter
  buf.writeUInt32LE(0, 32);           // colors used
  buf.writeUInt32LE(0, 36);           // colors important

  // XOR bitmap: BGRA, bottom-up
  for (let y = 0; y < size; y++) {
    const srcRow = size - 1 - y; // flip vertical
    for (let x = 0; x < size; x++) {
      const src = (srcRow * size + x) * 4;
      const dst = headerSize + (y * size + x) * 4;
      buf[dst]     = pixels[src + 2]; // B
      buf[dst + 1] = pixels[src + 1]; // G
      buf[dst + 2] = pixels[src];     // R
      buf[dst + 3] = pixels[src + 3]; // A
    }
  }
  // AND mask: all 0 (fully opaque, alpha handled by XOR)
  // already zeroed

  return buf;
}

// Load and parse source PNG
const pngBuf = readFileSync(SRC_PNG);
const { width, height, pixels } = parsePng(pngBuf);
console.log(`Source image: ${width}x${height}`);

const SIZES = [16, 32, 48, 64, 128, 256];

// Generate image buffers
const images = SIZES.map(size => {
  const resized = resize(pixels, width, height, size, size);
  if (size >= 256) {
    // embed as PNG
    return { size, data: encodePng(resized, size, size), isPng: true };
  } else {
    // embed as BMP DIB
    return { size, data: encodeBmpDib(resized, size), isPng: false };
  }
});

// ICO header
const icoHeader = Buffer.alloc(6);
icoHeader.writeUInt16LE(0, 0);  // reserved
icoHeader.writeUInt16LE(1, 2);  // type: ICO
icoHeader.writeUInt16LE(images.length, 4);

// Directory entries (16 bytes each)
const dirSize = images.length * 16;
let dataOffset = 6 + dirSize;

const dirs = [];
for (const img of images) {
  const dir = Buffer.alloc(16);
  dir[0] = img.size >= 256 ? 0 : img.size;  // width (0 = 256)
  dir[1] = img.size >= 256 ? 0 : img.size;  // height (0 = 256)
  dir[2] = 0;   // color count (0 = >256 colors)
  dir[3] = 0;   // reserved
  dir.writeUInt16LE(1, 4);  // planes
  dir.writeUInt16LE(32, 6); // bit count
  dir.writeUInt32LE(img.data.length, 8);
  dir.writeUInt32LE(dataOffset, 12);
  dataOffset += img.data.length;
  dirs.push(dir);
}

const ico = Buffer.concat([
  icoHeader,
  ...dirs,
  ...images.map(i => i.data),
]);

writeFileSync(ICO_OUT, ico);
console.log(`ICO written to ${ICO_OUT} (${Math.round(ico.length / 1024)} KB, ${SIZES.join("/")}px)`);

// Also write individual PNGs that Tauri expects
const tauriSizes = [32, 128];
for (const size of tauriSizes) {
  const resized = resize(pixels, width, height, size, size);
  const png = encodePng(resized, size, size);
  const name = size === 128 ? "128x128.png" : `${size}x${size}.png`;
  writeFileSync(join(ICONS_DIR, name), png);
  console.log(`  wrote ${name}`);
}
// 128@2x = 256x256
{
  const resized = resize(pixels, width, height, 256, 256);
  const png = encodePng(resized, 256, 256);
  writeFileSync(join(ICONS_DIR, "128x128@2x.png"), png);
  console.log("  wrote 128x128@2x.png");
}
console.log("Done.");
