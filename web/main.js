const params = new URLSearchParams(location.search);
const WASM = params.get('wasm') ?? 'chillsaver_web.wasm';
// * touch screens get the controls as buttons; ?touch=1 or ?touch=0 forces it
const TOUCH = params.has('touch')
  ? params.get('touch') !== '0'
  : matchMedia('(pointer: coarse)').matches;
const CELL_CSS = Math.max(6, Number(params.get('cell')) || (TOUCH ? 22 : 16));
// * when unset, picked from the window so the picture is about 360 rows tall
const PIXEL_CSS = Math.max(0, Number(params.get('px')) || 0);
const PIXEL_ROWS = 360;
// * and never narrower than this, for phones held upright
const PIXEL_COLUMNS = 220;

const canvas = document.querySelector('canvas');
const gl = canvas.getContext('webgl2', { antialias: false, alpha: false });
if (!gl) throw new Error('WebGL2 is not available');

// ? streaming needs the right MIME type from the server, so fall back to the slower way
async function load(url) {
  try {
    return await WebAssembly.instantiateStreaming(fetch(url), {});
  } catch {
    return WebAssembly.instantiate(await (await fetch(url)).arrayBuffer(), {});
  }
}
const { instance } = await load(WASM);
const core = instance.exports;

const VERTEX_SHADER = `#version 300 es
void main() {
  vec2 pixel = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
  gl_Position = vec4(pixel * 2.0 - 1.0, 0.0, 1.0);
}`;

// * one fullscreen triangle: each pixel finds its cell and its glyph, then mixes background and foreground
const FRAGMENT_SHADER = `#version 300 es
precision highp float;
precision highp int;
uniform sampler2D uCells;
uniform sampler2D uAtlas;
uniform sampler2D uPixels;
uniform ivec2 uPixelsSize;
uniform int uPixelSize;
uniform ivec2 uCellSize;
uniform float uHeight;
out vec4 color;
void main() {
  ivec2 pixel = ivec2(gl_FragCoord.x, uHeight - gl_FragCoord.y);
  ivec2 cell = pixel / uCellSize;
  ivec2 inside = pixel - cell * uCellSize;
  vec4 texel = texelFetch(uCells, ivec2(cell.x * 2, cell.y), 0);
  vec3 background = texelFetch(uCells, ivec2(cell.x * 2 + 1, cell.y), 0).rgb;
  int glyph = int(texel.r * 255.0 + 0.5);
  if (glyph == 0) {
    color = vec4(texelFetch(uPixels, min(pixel / uPixelSize, uPixelsSize - 1), 0).rgb, 1.0);
    return;
  }
  float coverage = texelFetch(uAtlas, ivec2(glyph % 16, glyph / 16) * uCellSize + inside, 0).a;
  color = vec4(mix(background, texel.gba, coverage), 1.0);
}`;

function compileShader(type, source) {
  const shader = gl.createShader(type);
  gl.shaderSource(shader, source);
  gl.compileShader(shader);
  if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS))
    throw new Error(gl.getShaderInfoLog(shader));
  return shader;
}

const program = gl.createProgram();
gl.attachShader(program, compileShader(gl.VERTEX_SHADER, VERTEX_SHADER));
gl.attachShader(program, compileShader(gl.FRAGMENT_SHADER, FRAGMENT_SHADER));
gl.linkProgram(program);
if (!gl.getProgramParameter(program, gl.LINK_STATUS))
  throw new Error(gl.getProgramInfoLog(program));
gl.useProgram(program);
gl.bindVertexArray(gl.createVertexArray());
const uniform = (name) => gl.getUniformLocation(program, name);
gl.uniform1i(uniform('uCells'), 0);
gl.uniform1i(uniform('uAtlas'), 1);
gl.uniform1i(uniform('uPixels'), 2);

function createTexture(unit) {
  const texture = gl.createTexture();
  gl.activeTexture(gl.TEXTURE0 + unit);
  gl.bindTexture(gl.TEXTURE_2D, texture);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
  return texture;
}
let cellTexture = null;
let pixelTexture = null;
let textureWidth = 0;
let textureHeight = 0;
let pixelSize = 1;
let atlasTexture = null;

function buildAtlas(cellWidth, cellHeight) {
  const atlas = new OffscreenCanvas(cellWidth * 16, cellHeight * 16);
  const context = atlas.getContext('2d');
  context.fillStyle = '#fff';
  context.font = `${Math.round(cellHeight * 0.8)}px ui-monospace, Menlo, Consolas, monospace`;
  context.textAlign = 'center';
  context.textBaseline = 'middle';
  const shade = { '░': 0.25, '▒': 0.5, '▓': 0.75 };
  for (let code = 1; code < 256; code++) {
    const glyph = String.fromCodePoint(core.glyph(code));
    if (glyph === ' ') continue;
    const x = (code % 16) * cellWidth;
    const y = Math.floor(code / 16) * cellHeight;
    const half = Math.round(cellHeight / 2);
    if (glyph === '█') context.fillRect(x, y, cellWidth, cellHeight);
    else if (glyph === '▀') context.fillRect(x, y, cellWidth, half);
    else if (glyph === '▄')
      context.fillRect(x, y + half, cellWidth, cellHeight - half);
    else if (glyph in shade) {
      context.globalAlpha = shade[glyph];
      context.fillRect(x, y, cellWidth, cellHeight);
      context.globalAlpha = 1;
    } else {
      context.save();
      context.beginPath();
      context.rect(x, y, cellWidth, cellHeight);
      context.clip();
      context.fillText(glyph, x + cellWidth / 2, y + cellHeight / 2 + 1);
      context.restore();
    }
  }
  if (atlasTexture) gl.deleteTexture(atlasTexture);
  atlasTexture = createTexture(1);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, atlas);
}

let columns = 0;
let rows = 0;
let started = false;

// * gives the local clock to the core, it follows it while time is live
const SEED = Math.floor(Math.random() * 2 ** 31);
function sync() {
  const date = new Date();
  core.sync(
    date.getHours() + date.getMinutes() / 60 + date.getSeconds() / 3600,
    date.getMonth() + 1,
    SEED,
  );
}

let cellCssWidth = 1;
let cellCssHeight = 1;
function layout() {
  const pixelRatio = window.devicePixelRatio || 1;
  const cellHeight = Math.max(2, Math.round(CELL_CSS * pixelRatio));
  const cellWidth = Math.max(1, Math.round(cellHeight / 2));
  cellCssWidth = cellWidth / pixelRatio;
  cellCssHeight = cellHeight / pixelRatio;
  const box = canvas.parentElement.getBoundingClientRect();
  canvas.width = Math.max(1, Math.round(box.width * pixelRatio));
  canvas.height = Math.max(1, Math.round(box.height * pixelRatio));
  columns = Math.ceil(canvas.width / cellWidth);
  rows = Math.ceil(canvas.height / cellHeight);
  buildAtlas(cellWidth, cellHeight);
  if (cellTexture) gl.deleteTexture(cellTexture);
  cellTexture = createTexture(0);
  gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, columns * 2, rows);
  gl.viewport(0, 0, canvas.width, canvas.height);
  gl.uniform2i(uniform('uCellSize'), cellWidth, cellHeight);
  gl.uniform1f(uniform('uHeight'), canvas.height);
  const fit = Math.min(
    Math.round(canvas.height / PIXEL_ROWS),
    Math.floor(canvas.width / PIXEL_COLUMNS),
  );
  pixelSize = PIXEL_CSS
    ? Math.max(1, Math.round(PIXEL_CSS * pixelRatio))
    : Math.max(2, fit);
  if (started) core.resize(columns, rows);
  else {
    core.init(columns, rows, TOUCH ? 1 : 0, document.fullscreenEnabled ? 1 : 0);
    sync();
    started = true;
  }
  core.set_pixel_base(
    Math.ceil(canvas.width / pixelSize),
    Math.ceil(canvas.height / pixelSize),
  );
}

layout();
new ResizeObserver(layout).observe(canvas.parentElement);

// * every other URL parameter is a setting: ?company=solaire&hide=crow&bonfire=low
const LOCAL = new Set(['wasm', 'cell', 'px', 'touch']);
const encoder = new TextEncoder();
function set(key, value) {
  const bytes = encoder.encode(`${key}=${value}`).subarray(0, 256);
  new Uint8Array(core.memory.buffer, core.scratch_pointer(), 256).set(bytes);
  return core.set(bytes.length) === 1;
}
const settings = [...params].filter(([key]) => !LOCAL.has(key));
settings.sort(
  ([first], [second]) => (second === 'scene') - (first === 'scene'),
);
for (const [key, value] of settings) {
  if (!set(key, value)) console.warn(`chillsaver: ignored ${key}=${value}`);
}

function fullscreen() {
  if (!document.fullscreenEnabled) return;
  if (document.fullscreenElement) document.exitFullscreen();
  else document.documentElement.requestFullscreen();
}

const SPECIAL = { ArrowLeft: 1, ArrowRight: 2, ArrowUp: 3, ArrowDown: 4 };
addEventListener('keydown', (event) => {
  if (event.ctrlKey || event.metaKey || event.altKey) return;
  if (event.key === 'inside') return fullscreen();
  const code =
    SPECIAL[event.key] ??
    (event.key.length === 1 ? event.key.codePointAt(0) : 0);
  if (code) {
    core.key(code);
    event.preventDefault();
  }
});

// * a click or a tap goes to the controls, a swipe sideways changes the scene
const SWIPE_CSS = 60;
let pressed = null;
canvas.addEventListener('pointerdown', (event) => {
  pressed = { x: event.clientX, y: event.clientY };
});
canvas.addEventListener('pointercancel', () => {
  pressed = null;
});
canvas.addEventListener('pointerup', (event) => {
  if (!pressed) return;
  const [dx, dy] = [event.clientX - pressed.x, event.clientY - pressed.y];
  pressed = null;
  if (Math.abs(dx) > SWIPE_CSS && Math.abs(dx) > 2 * Math.abs(dy)) {
    core.key(dx < 0 ? SPECIAL.ArrowRight : SPECIAL.ArrowLeft);
    return;
  }
  const box = canvas.getBoundingClientRect();
  const key = core.click(
    Math.floor((event.clientX - box.left) / cellCssWidth),
    Math.floor((event.clientY - box.top) / cellCssHeight),
  );
  // ? fullscreen is handled by the page and must be asked for inside the tap
  if (key === 'inside'.codePointAt(0)) fullscreen();
});

// * keeps the screen awake; the browser drops the lock when the page is hidden, so ask again when it is back
async function stayAwake() {
  try {
    if (document.visibilityState === 'visible')
      await navigator.wakeLock?.request('screen');
  } catch {
    // refused (for example on low battery), the page works the same without it
  }
}
stayAwake();
document.addEventListener('visibilitychange', stayAwake);

let last = performance.now();
function frame(now) {
  const elapsed = Math.min(now - last, 250) / 1000;
  last = now;
  sync();
  const cells = core.tick(elapsed);
  gl.activeTexture(gl.TEXTURE0);
  gl.bindTexture(gl.TEXTURE_2D, cellTexture);
  gl.texSubImage2D(
    gl.TEXTURE_2D,
    0,
    0,
    0,
    columns * 2,
    rows,
    gl.RGBA,
    gl.UNSIGNED_BYTE,
    new Uint8Array(core.memory.buffer, cells, columns * rows * 8),
  );
  const pixelWidth = core.pixels_width();
  const pixelHeight = core.pixels_height();
  if (pixelWidth > 0) {
    if (pixelWidth !== textureWidth || pixelHeight !== textureHeight) {
      if (pixelTexture) gl.deleteTexture(pixelTexture);
      pixelTexture = createTexture(2);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGB8, pixelWidth, pixelHeight);
      textureWidth = pixelWidth;
      textureHeight = pixelHeight;
      gl.uniform2i(uniform('uPixelsSize'), pixelWidth, pixelHeight);
    }
    gl.activeTexture(gl.TEXTURE2);
    gl.bindTexture(gl.TEXTURE_2D, pixelTexture);
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    gl.texSubImage2D(
      gl.TEXTURE_2D,
      0,
      0,
      0,
      pixelWidth,
      pixelHeight,
      gl.RGB,
      gl.UNSIGNED_BYTE,
      new Uint8Array(
        core.memory.buffer,
        core.pixels_pointer(),
        pixelWidth * pixelHeight * 3,
      ),
    );
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 4);
    gl.uniform1i(uniform('uPixelSize'), pixelSize * core.scale());
  }
  gl.drawArrays(gl.TRIANGLES, 0, 3);
  requestAnimationFrame(frame);
}
requestAnimationFrame(frame);
