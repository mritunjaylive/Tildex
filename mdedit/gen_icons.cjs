const fs = require('fs');
const zlib = require('zlib');
const path = require('path');

function makePng(w, h, r, g, b) {
  const sig = Buffer.from([0x89,0x50,0x4E,0x47,0x0D,0x0A,0x1A,0x0A]);

  // CRC32 table
  const table = new Uint32Array(256);
  for (let i = 0; i < 256; i++) {
    let c = i;
    for (let k = 0; k < 8; k++) c = (c & 1) ? (0xEDB88320 ^ (c >>> 1)) : (c >>> 1);
    table[i] = c;
  }

  function crc32(buf) {
    let crc = 0xFFFFFFFF;
    for (const byte of buf) crc = table[(crc ^ byte) & 0xFF] ^ (crc >>> 8);
    return (crc ^ 0xFFFFFFFF) >>> 0;
  }

  function chunk(type, data) {
    const t = Buffer.from(type, 'ascii');
    const len = Buffer.alloc(4);
    len.writeUInt32BE(data.length, 0);
    const crcInput = Buffer.concat([t, data]);
    const crcVal = Buffer.alloc(4);
    crcVal.writeUInt32BE(crc32(crcInput), 0);
    return Buffer.concat([len, t, data, crcVal]);
  }

  // IHDR chunk
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0);
  ihdr.writeUInt32BE(h, 4);
  ihdr[8] = 8;  // bit depth
  ihdr[9] = 2;  // color type: RGB
  ihdr[10] = 0; // compression
  ihdr[11] = 0; // filter
  ihdr[12] = 0; // interlace

  // Raw pixel data: filter byte 0 + RGB per row
  const scanlines = [];
  for (let y = 0; y < h; y++) {
    const row = Buffer.alloc(1 + w * 3);
    row[0] = 0; // filter: None
    for (let x = 0; x < w; x++) {
      row[1 + x * 3] = r;
      row[2 + x * 3] = g;
      row[3 + x * 3] = b;
    }
    scanlines.push(row);
  }
  const raw = Buffer.concat(scanlines);
  const compressed = zlib.deflateSync(raw, { level: 6 });

  return Buffer.concat([
    sig,
    chunk('IHDR', ihdr),
    chunk('IDAT', compressed),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

const dir = path.join(__dirname, 'src-tauri', 'icons');

const p32   = makePng(32,  32,  0x00, 0x78, 0xD4);
const p128  = makePng(128, 128, 0x00, 0x78, 0xD4);
const p256  = makePng(256, 256, 0x00, 0x78, 0xD4);

// Write to temp files first, then rename to avoid file-lock issues
const tmpSuffix = '_new.png';
fs.writeFileSync(path.join(dir, '32x32'      + tmpSuffix), p32);
fs.writeFileSync(path.join(dir, '128x128'    + tmpSuffix), p128);
fs.writeFileSync(path.join(dir, '128x128@2x' + tmpSuffix), p256);

// Replace originals
fs.renameSync(path.join(dir, '32x32'      + tmpSuffix), path.join(dir, '32x32.png'));
fs.renameSync(path.join(dir, '128x128'    + tmpSuffix), path.join(dir, '128x128.png'));
fs.renameSync(path.join(dir, '128x128@2x' + tmpSuffix), path.join(dir, '128x128@2x.png'));

console.log('32x32.png:',       p32.length, 'bytes');
console.log('128x128.png:',     p128.length, 'bytes');
console.log('128x128@2x.png:',  p256.length, 'bytes');
console.log('Done.');
