// * the page of the browser front end: loads the core, hands it the clock, keys and taps, and shows its picture with WebGL

// * room kept between the controls and the edges of the page, rounded to whole cells
const PADDING_CSS = 12;
// * without ?px the picture is about this many rows tall
const PIXEL_ROWS = 360;
// * and never narrower than this, for phones held upright
const PIXEL_COLUMNS = 220;
// * a drag sideways longer than this is a swipe
const SWIPE_CSS = 60;
// * how much text the scratch of the core takes
const SCRATCH = 4096;
const STORE = 'kd-chillsaver-settings';
const REPOSITORY = 'https://github.com/KostaD02/chillsaver';
// * parameters the page keeps for itself, every other one is a setting: ?company=solaire&hide=crow&bonfire=low
const LOCAL = new Set(['wasm', 'cell', 'px', 'touch', 'reset']);
// * the codes the core knows the arrow keys by
const ARROWS = { ArrowLeft: 1, ArrowRight: 2, ArrowUp: 3, ArrowDown: 4 };
// * the one key the page handles itself; the core hands it back when it is tapped in the controls
const FULLSCREEN_KEY = 'f';
const FONT =
  '"JetBrains Mono", "Fira Code", ui-monospace, Menlo, Consolas, monospace';
// * how solid each shade character is
const SHADES = { '░': 0.25, '▒': 0.5, '▓': 0.75 };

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

async function initMainJs() {
  helloFromConsole();

  const params = new URLSearchParams(location.search);
  // * touch screens get the controls as buttons; ?touch=1 or ?touch=0 forces it
  const touch = params.has('touch')
    ? params.get('touch') !== '0'
    : matchMedia('(pointer: coarse)').matches;
  const cellCss = Math.max(6, Number(params.get('cell')) || (touch ? 22 : 16));
  const pixelCss = Math.max(0, Number(params.get('px')) || 0);
  // * anything that differs between visits, so the weather does too
  const seed = Math.floor(Math.random() * 2 ** 31);

  const canvas = document.querySelector('canvas');
  const gl = canvas.getContext('webgl2', { antialias: false, alpha: false });

  if (!gl) {
    throw new Error('WebGL2 is not available');
  }

  const core = await loadCore(params.get('wasm') ?? 'chillsaver_web.wasm');
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();
  const uniform = initProgram();

  let started = false;
  let columns = 0;
  let rows = 0;
  let cellCssWidth = 1;
  let cellCssHeight = 1;
  let pixelSize = 1;
  let atlasTexture = null;
  let cellTexture = null;
  let pixelTexture = null;
  let pixelTextureWidth = 0;
  let pixelTextureHeight = 0;
  let lastFrame = 0;

  handleResize();
  new ResizeObserver(handleResize).observe(canvas.parentElement);

  initSettings();
  initKeys();
  initPointer();
  initWakeLock();

  lastFrame = performance.now();
  requestAnimationFrame(handleFrame);

  // ? streaming needs the right MIME type from the server, so fall back to the slower way
  async function loadCore(url) {
    try {
      const { instance } = await WebAssembly.instantiateStreaming(
        fetch(url),
        {},
      );

      return instance.exports;
    } catch {
      const response = await fetch(url);
      const { instance } = await WebAssembly.instantiate(
        await response.arrayBuffer(),
        {},
      );

      return instance.exports;
    }
  }

  // * the one program of the page; returns where a uniform is, by its name
  function initProgram() {
    const program = gl.createProgram();

    gl.attachShader(program, compileShader(gl.VERTEX_SHADER, VERTEX_SHADER));
    gl.attachShader(
      program,
      compileShader(gl.FRAGMENT_SHADER, FRAGMENT_SHADER),
    );
    gl.linkProgram(program);

    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
      throw new Error(gl.getProgramInfoLog(program));
    }

    gl.useProgram(program);
    gl.bindVertexArray(gl.createVertexArray());

    const locate = (name) => gl.getUniformLocation(program, name);

    gl.uniform1i(locate('uCells'), 0);
    gl.uniform1i(locate('uAtlas'), 1);
    gl.uniform1i(locate('uPixels'), 2);

    return locate;
  }

  function compileShader(type, source) {
    const shader = gl.createShader(type);

    gl.shaderSource(shader, source);
    gl.compileShader(shader);

    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
      throw new Error(gl.getShaderInfoLog(shader));
    }

    return shader;
  }

  // * a new texture on this unit, left bound there
  function createTexture(unit) {
    const texture = gl.createTexture();

    gl.activeTexture(gl.TEXTURE0 + unit);
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);

    return texture;
  }

  // * fits everything to the window: the canvas, the grid of cells, the glyphs and the size of a picture pixel
  function handleResize() {
    const pixelRatio = window.devicePixelRatio || 1;
    const cellHeight = Math.max(2, Math.round(cellCss * pixelRatio));
    const cellWidth = Math.max(1, Math.round(cellHeight / 2));
    const box = canvas.parentElement.getBoundingClientRect();

    cellCssWidth = cellWidth / pixelRatio;
    cellCssHeight = cellHeight / pixelRatio;
    canvas.width = Math.max(1, Math.round(box.width * pixelRatio));
    canvas.height = Math.max(1, Math.round(box.height * pixelRatio));
    columns = Math.ceil(canvas.width / cellWidth);
    rows = Math.ceil(canvas.height / cellHeight);
    pixelSize = pickPixelSize(pixelRatio);

    buildAtlas(cellWidth, cellHeight);
    resizeCellTexture();
    gl.viewport(0, 0, canvas.width, canvas.height);
    gl.uniform2i(uniform('uCellSize'), cellWidth, cellHeight);
    gl.uniform1f(uniform('uHeight'), canvas.height);

    resizeCore();
  }

  // * device pixels to one pixel of the picture: what ?px asks for, or what makes it about PIXEL_ROWS tall
  function pickPixelSize(pixelRatio) {
    if (pixelCss) {
      return Math.max(1, Math.round(pixelCss * pixelRatio));
    }

    const fit = Math.min(
      Math.round(canvas.height / PIXEL_ROWS),
      Math.floor(canvas.width / PIXEL_COLUMNS),
    );

    return Math.max(2, fit);
  }

  // * every glyph the core can ask for, drawn once at the size of a cell, 16 to a row
  function buildAtlas(cellWidth, cellHeight) {
    const atlas = new OffscreenCanvas(cellWidth * 16, cellHeight * 16);
    const context = atlas.getContext('2d');

    context.fillStyle = '#fff';
    context.font = `${Math.round(cellHeight * 0.8)}px ${FONT}`;
    context.textAlign = 'center';
    context.textBaseline = 'middle';

    for (let code = 1; code < 256; code++) {
      const glyph = String.fromCodePoint(core.glyph(code));

      if (glyph !== ' ') {
        const x = (code % 16) * cellWidth;
        const y = Math.floor(code / 16) * cellHeight;

        drawGlyph(context, glyph, x, y, cellWidth, cellHeight);
      }
    }

    if (atlasTexture) {
      gl.deleteTexture(atlasTexture);
    }

    atlasTexture = createTexture(1);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, atlas);
  }

  // ? blocks and shades are filled by hand, a font would leave gaps between the cells
  function drawGlyph(context, glyph, x, y, width, height) {
    const half = Math.round(height / 2);

    if (glyph === '█') {
      context.fillRect(x, y, width, height);
      return;
    }

    if (glyph === '▀') {
      context.fillRect(x, y, width, half);
      return;
    }

    if (glyph === '▄') {
      context.fillRect(x, y + half, width, height - half);
      return;
    }

    if (glyph in SHADES) {
      context.globalAlpha = SHADES[glyph];
      context.fillRect(x, y, width, height);
      context.globalAlpha = 1;
      return;
    }

    context.save();
    context.beginPath();
    context.rect(x, y, width, height);
    context.clip();
    context.fillText(glyph, x + width / 2, y + height / 2 + 1);
    context.restore();
  }

  // * two texels to a cell: the glyph with its foreground, then the background
  function resizeCellTexture() {
    if (cellTexture) {
      gl.deleteTexture(cellTexture);
    }

    cellTexture = createTexture(0);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, columns * 2, rows);
  }

  function resizePixelTexture(width, height) {
    if (pixelTexture) {
      gl.deleteTexture(pixelTexture);
    }

    pixelTexture = createTexture(2);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGB8, width, height);
    gl.uniform2i(uniform('uPixelsSize'), width, height);
    pixelTextureWidth = width;
    pixelTextureHeight = height;
  }

  // * tells the core the size of the page, and starts it the first time
  function resizeCore() {
    if (started) {
      core.resize(columns, rows);
    } else {
      core.init(
        columns,
        rows,
        touch ? 1 : 0,
        document.fullscreenEnabled ? 1 : 0,
      );
      syncClock();
      started = true;
    }

    core.set_padding(
      Math.round(PADDING_CSS / cellCssWidth),
      Math.round(PADDING_CSS / cellCssHeight),
    );
    core.set_pixel_base(
      Math.ceil(canvas.width / pixelSize),
      Math.ceil(canvas.height / pixelSize),
    );
  }

  // * gives the local clock to the core, it follows it while time is live
  function syncClock() {
    const date = new Date();

    core.sync(
      date.getHours() + date.getMinutes() / 60 + date.getSeconds() / 3600,
      date.getMonth() + 1,
      seed,
    );
  }

  function handleFrame(now) {
    const elapsed = Math.min(now - lastFrame, 250) / 1000;

    lastFrame = now;
    syncClock();
    uploadCells(core.tick(elapsed));
    uploadPixels();
    gl.drawArrays(gl.TRIANGLES, 0, 3);

    requestAnimationFrame(handleFrame);
  }

  // * the grid of cells the core keeps at this pointer: the controls, or the whole picture in text mode
  function uploadCells(pointer) {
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
      new Uint8Array(core.memory.buffer, pointer, columns * rows * 8),
    );
  }

  // * the picture, three bytes to a pixel
  function uploadPixels() {
    const width = core.pixels_width();
    const height = core.pixels_height();

    if (width <= 0) {
      return;
    }

    if (width !== pixelTextureWidth || height !== pixelTextureHeight) {
      resizePixelTexture(width, height);
    }

    gl.activeTexture(gl.TEXTURE2);
    gl.bindTexture(gl.TEXTURE_2D, pixelTexture);
    // ? rows of three bytes do not end on the four the upload expects
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    gl.texSubImage2D(
      gl.TEXTURE_2D,
      0,
      0,
      0,
      width,
      height,
      gl.RGB,
      gl.UNSIGNED_BYTE,
      new Uint8Array(
        core.memory.buffer,
        core.pixels_pointer(),
        width * height * 3,
      ),
    );
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 4);
    gl.uniform1i(uniform('uPixelSize'), pixelSize * core.scale());
  }

  // * text for the core goes through its scratch; returns how much of it was written
  function writeScratch(text) {
    const bytes = encoder.encode(text).subarray(0, SCRATCH);
    const scratch = new Uint8Array(
      core.memory.buffer,
      core.scratch_pointer(),
      SCRATCH,
    );

    scratch.set(bytes);

    return bytes.length;
  }

  // * what was chosen on the last visit comes back first, then the address has the last word; ?reset forgets it
  function initSettings() {
    if (params.has('reset')) {
      clearStore();
    }

    let kept = readStore();

    core.restore(writeScratch(kept));
    applyAddress();

    setInterval(save, 1000);
    addEventListener('pagehide', save);
    document.addEventListener('visibilitychange', save);

    function applyAddress() {
      const settings = [...params].filter(([key]) => !LOCAL.has(key));

      // ? object names belong to a scene, so the scene is set first
      settings.sort(
        ([first], [second]) => (second === 'scene') - (first === 'scene'),
      );

      for (const [key, value] of settings) {
        if (!set(key, value)) {
          console.warn(`chillsaver: ignored ${key}=${value}`);
        }
      }
    }

    function set(key, value) {
      return core.set(writeScratch(`${key}=${value}`)) === 1;
    }

    // * keeps what is chosen now for the next visit, when it changed
    function save() {
      const settings = readSettings();

      if (settings !== kept && writeStore(settings)) {
        kept = settings;
      }
    }

    function readSettings() {
      // ? asked for first: writing it down may move the memory the pointer is read from
      const length = core.settings();
      const bytes = new Uint8Array(
        core.memory.buffer,
        core.settings_pointer(),
        length,
      );

      return decoder.decode(bytes);
    }

    // ? storage can throw (private mode, a full disk), the page works the same without it
    function readStore() {
      try {
        return localStorage.getItem(STORE) ?? '';
      } catch {
        return '';
      }
    }

    function writeStore(text) {
      try {
        localStorage.setItem(STORE, text);
        return true;
      } catch {
        return false;
      }
    }

    function clearStore() {
      try {
        localStorage.removeItem(STORE);
      } catch {}
    }
  }

  function initKeys() {
    addEventListener('keydown', handleKeydown);

    function handleKeydown(event) {
      if (event.ctrlKey || event.metaKey || event.altKey) {
        return;
      }

      if (event.key === FULLSCREEN_KEY) {
        toggleFullscreen();
        return;
      }

      const code = keyCode(event.key);

      if (!code) {
        return;
      }

      core.key(code);
      event.preventDefault();
    }

    // * an arrow by its own code, a character by its code point, anything else is not for the core
    function keyCode(key) {
      return ARROWS[key] ?? (key.length === 1 ? key.codePointAt(0) : 0);
    }
  }

  // * a click or a tap goes to the controls, a swipe sideways changes the scene
  function initPointer() {
    let pressed = null;

    canvas.addEventListener('pointerdown', handlePointerDown);
    canvas.addEventListener('pointercancel', handlePointerCancel);
    canvas.addEventListener('pointerup', handlePointerUp);

    function handlePointerDown(event) {
      pressed = { x: event.clientX, y: event.clientY };
    }

    function handlePointerCancel() {
      pressed = null;
    }

    function handlePointerUp(event) {
      if (!pressed) {
        return;
      }

      const dx = event.clientX - pressed.x;
      const dy = event.clientY - pressed.y;

      pressed = null;

      if (isSwipe(dx, dy)) {
        core.key(dx < 0 ? ARROWS.ArrowRight : ARROWS.ArrowLeft);
        return;
      }

      handleTap(event);
    }

    function isSwipe(dx, dy) {
      return Math.abs(dx) > SWIPE_CSS && Math.abs(dx) > 2 * Math.abs(dy);
    }

    function handleTap(event) {
      const box = canvas.getBoundingClientRect();
      const key = core.click(
        Math.floor((event.clientX - box.left) / cellCssWidth),
        Math.floor((event.clientY - box.top) / cellCssHeight),
      );

      // ? fullscreen is handled by the page and must be asked for inside the tap
      if (key === FULLSCREEN_KEY.codePointAt(0)) {
        toggleFullscreen();
      }
    }
  }

  // * keeps the screen awake; the browser drops the lock when the page is hidden, so ask again when it is back
  function initWakeLock() {
    stayAwake();
    document.addEventListener('visibilitychange', stayAwake);

    async function stayAwake() {
      if (document.visibilityState !== 'visible') {
        return;
      }

      try {
        await navigator.wakeLock?.request('screen');
      } catch {
        // refused (for example on low battery), the page works the same without it
      }
    }
  }

  function toggleFullscreen() {
    if (!document.fullscreenEnabled) {
      return;
    }

    if (document.fullscreenElement) {
      document.exitFullscreen();
    } else {
      document.documentElement.requestFullscreen();
    }
  }

  function helloFromConsole() {
    console.log(
      '%cWelcome to Chillsaver',
      'color:#64ffda;font-size:28px;font-weight:bold',
    );
    console.log(
      '%cIf you like it, star it on GitHub!',
      'color:#64ffda;font-size:20px;font-weight:bold',
    );
    // ? on a line of its own and unstyled, so the console makes it a link
    console.log(REPOSITORY);
  }
}

initMainJs();
