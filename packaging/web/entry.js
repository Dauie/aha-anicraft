// Aha Flipbook browser entry. Store packages add the blocking startup dialog before this module.
const canvas = document.getElementById('anicraft_canvas');
const loading = document.getElementById('anicraft_loading');
const store = document.documentElement.hasAttribute('data-aha-store');
const panel = document.getElementById('aha-startup');
const startup = window.ahaStartup;
let phase = 'loading';
const events = new AbortController();
const options = {signal: events.signal};

function fail(reason) {
  if (phase === 'ready' || phase === 'failed') return;
  const graphics = reason === 'graphics' || reason?.type === 'webglcontextlost';
  const category = graphics ? 'graphics' : reason === 'startup' ? 'startup' : 'editor';
  // No exception strings, document paths, URLs or user data in the startup log.
  console.error('Aha Flipbook could not start:', category);
  phase = 'failed';
  events.abort();
  canvas.inert = true;
  const message = graphics
    ? 'Aha Flipbook needs WebGL. Try a browser with WebGL support or check your graphics settings, then reload.'
    : 'Aha Flipbook could not start. Reload to try again.';
  loading.textContent = message;
  loading.setAttribute('role', 'alert');
  document.documentElement.setAttribute('data-start-failed', '');
  if (store && typeof startup?.failed === 'function') startup.failed();
  if (panel?.open) {
    panel.setAttribute('data-failed', '');
    const status = document.getElementById('aha-startup-status');
    if (status) status.textContent = message;
    else panel.textContent = message;
  }
}

function interactive() {
  if (phase !== 'loading') return;
  phase = 'waiting-for-paint';
  performance.mark('flipbook-input-ready');
  if (store) startup.interactive();
}

function painted() {
  if (phase !== 'waiting-for-paint') return;
  phase = 'presenting';
  performance.mark('flipbook-painted');
  presentWhenVisible();
}

function presentWhenVisible() {
  // The renderer has reached its final layer. Yield a rendering opportunity before revealing.
  requestAnimationFrame(() => {
    if (phase !== 'presenting') return;
    if (!canvas.isConnected || !canvas.width || !canvas.height) return fail();
    if (document.hidden) {
      document.addEventListener('visibilitychange', presentWhenVisible, {...options, once: true});
      return;
    }
    if (store) {
      if (!panel.matches(':modal')) return fail();
      startup.framePresented(canvas);
    }
    requestAnimationFrame(() => {
      if (phase !== 'presenting') return;
      if (store && panel.isConnected) return fail();
      if (!store) canvas.focus({preventScroll: true});
      if (document.activeElement !== canvas || !canvas.isConnected) return fail();
      phase = 'ready';
      events.abort();
      loading.remove();
      performance.mark('flipbook-revealed');
    });
  });
}

// A browser can redact a CSP blocked URI down to the scheme alone. Match only the
// exact redaction or a complete extension origin, never a substring of a page URL.
function extensionSource(value, allowRedacted = false) {
  if (allowRedacted && (value === 'moz-extension' || value === 'moz-extension:' || value === 'chrome-extension')) return true;
  return typeof value === 'string' && /^(?:moz|chrome)-extension:\/\/[a-zA-Z0-9-]+(?:[/?#][^\s]*)?$/.test(value);
}

async function start() {
  if (store && (!panel?.matches(':modal') || !startup ||
      !['interactive', 'framePresented', 'failed'].every(key => typeof startup[key] === 'function'))) {
    return fail('startup');
  }
  if (!store && (panel || startup)) return fail('startup');
  window.addEventListener('error', event => {
    // Do not let an unrelated extension's own exception abort a working editor.
    if (event.isTrusted && extensionSource(event.filename)) {
      console.warn('An extension reported an error during startup.');
      return;
    }
    fail(event);
  }, options);
  window.addEventListener('unhandledrejection', fail, options);
  canvas.addEventListener('webglcontextlost', fail, options);
  canvas.addEventListener('flipbook-start-failed', fail, options);
  canvas.addEventListener('flipbook-graphics-failed', () => fail('graphics'), options);
  canvas.addEventListener('flipbook-input-ready', interactive, options);
  canvas.addEventListener('flipbook-painted', painted, options);
  const {default: init} = await import('./anicraft.js');
  await init();
}

document.addEventListener('securitypolicyviolation', event => {
  // Observe every violation without logging a URL, script sample or extension ID.
  performance.mark('flipbook-policy-violation');
  console.error('Content security policy violation:', event.effectiveDirective);
  if (event.isTrusted && extensionSource(event.blockedURI, true)) return;
  fail('startup');
});
start().catch(() => fail('editor'));
