// AWL_147 Quick Browse: run in Awl Web's hidden search pages after each
// load. It reads the visible results back as plain text and addresses and
// posts one message per page. It changes nothing on the page except opening
// a collapsed AI Overview ("Show more") once and hiding its source cards
// while reading it.
(() => {
  if (window.top !== window || window.__awlQuickBrowse) return;
  const host = location.hostname;
  const isGoogle = (h) => /(^|\.)google\.[a-z.]+$/.test(h);
  const google = isGoogle(host);
  const bing = /(^|\.)bing\.com$/.test(host) && location.pathname.startsWith('/images');
  const blocked = google && (location.pathname.startsWith('/sorry') || /^consent\./.test(host));
  if (!google && !bing) return;
  window.__awlQuickBrowse = true;
  // Google's check page carries the search in its "continue" address.
  const params = new URLSearchParams(location.search);
  let q = params.get('q') || '';
  if (blocked && params.get('continue')) {
    try { q = new URL(params.get('continue')).searchParams.get('q') || q; } catch (e) {}
  }
  const send = (o) => { o.q = q; window.chrome.webview.postMessage(JSON.stringify(o)); };
  const t0 = Date.now();
  const clean = (t) => (t || '').replace(/\s+/g, ' ').trim();
  const hostOf = (u) => { try { return new URL(u).hostname.replace(/^www\./, ''); } catch (e) { return ''; } };

  if (blocked || document.querySelector('#captcha-form')) {
    send({ kind: 'web', error: 'Google wants a quick check before it shows results' });
    return;
  }

  // Google may wrap a result's address in google.com/url?url=… .
  function unwrap(u) {
    try {
      const p = new URL(u);
      if (isGoogle(p.hostname) && p.pathname === '/url') {
        return p.searchParams.get('url') || p.searchParams.get('q') || u;
      }
    } catch (e) {}
    return u;
  }
  function results() {
    const out = [], seen = new Set();
    const root = document.querySelector('#rso') || document.querySelector('#search') || document.body;
    for (const h of root.querySelectorAll('a h3, a [role="heading"]')) {
      const a = h.closest('a');
      if (!a) continue;
      const u = unwrap(a.href || '');
      if (!/^https?:\/\//.test(u) || seen.has(u)) continue;
      const site = hostOf(u);
      if (isGoogle(site) && !/^(maps|support|developers|blog|cloud)\./.test(site)) continue;
      const title = clean(h.innerText);
      if (!title) continue;
      seen.add(u);
      let snippet = '';
      let b = a;
      for (let k = 0; k < 8 && b.parentElement; k++) {
        const up = b.parentElement;
        if (up.querySelectorAll('a h3').length > 1) break;
        b = up;
        const s = b.querySelector('.VwiC3b, [data-sncf="1"], [style*="line-clamp"]');
        if (s && clean(s.innerText).length > 20) { snippet = clean(s.innerText); break; }
        const line = (b.innerText || '').split('\n').map(clean).find((x) => x.length > 60 && x !== title);
        if (line) { snippet = line; break; }
      }
      out.push({ title: title.slice(0, 160), url: u.slice(0, 2000), site, snippet: snippet.slice(0, 320) });
      if (out.length >= 6) break;
    }
    return out;
  }

  let expanded = false;
  function overview() {
    let head = null;
    for (const e of document.querySelectorAll('h1, h2, h3, div, span, strong')) {
      if (e.childElementCount === 0 && clean(e.textContent) === 'AI Overview') { head = e; break; }
    }
    if (!head) return null;
    let box = null, c = head;
    for (let k = 0; k < 12 && c.parentElement; k++) {
      c = c.parentElement;
      if (c.querySelector('#rso a h3')) break;
      if ((c.innerText || '').length > 200) { box = c; break; }
    }
    if (!box) return null;
    if (!expanded) {
      for (const e of box.querySelectorAll('[role="button"], button, div[aria-expanded="false"]')) {
        if (/^show (more|all)$/i.test(clean(e.textContent))) { e.click(); expanded = true; break; }
      }
    }
    // Leave out the source cards (links out) and citation chips (buttons).
    for (const a of box.querySelectorAll('a[href]')) {
      if (/^https?:/.test(a.href) && !isGoogle(hostOf(a.href))) a.style.display = 'none';
    }
    const chips = new Set([...box.querySelectorAll('[role="button"], button')].map((e) => clean(e.textContent)));
    const skip = /^(AI Overview|Show more|Show all|Learn more|Thank you|Listen|Share|Feedback|Generating.*|AI responses may include mistakes.*|Your feedback helps.*|Dive deeper in AI Mode.*|\[Highlight (start|end)\]|\+\d+)$/i;
    const lines = (box.innerText || '').split('\n').map(clean)
      .filter((x) => x && !skip.test(x) && !chips.has(x) && !/(\.\.\.|…)$/.test(x));
    // Highlighted phrases split a sentence: rejoin pieces that start with
    // punctuation.
    const joined = [];
    for (const x of lines) {
      if (joined.length && /^[.,;:)!?]/.test(x)) joined[joined.length - 1] += x;
      else joined.push(x);
    }
    const text = joined.join('\n');
    return text.length > 40 ? { label: 'AI Overview', text: text.slice(0, 1600) } : null;
  }
  function snippet() {
    const e = document.querySelector('.hgKElc, [data-attrid="wa:/description"] span, [data-attrid="description"] span');
    const t = e && clean(e.innerText);
    return t && t.length > 30 ? { label: 'From the web', text: t.slice(0, 1200) } : null;
  }

  function images() {
    const out = [], seen = new Set();
    for (const a of document.querySelectorAll('a.iusc')) {
      try {
        const m = JSON.parse(a.getAttribute('m') || '{}');
        if (!m.murl || !m.turl || seen.has(m.murl)) continue;
        seen.add(m.murl);
        out.push({
          title: clean(m.t).slice(0, 160),
          url: String(m.murl).slice(0, 2000),
          page: String(m.purl || '').slice(0, 2000),
          thumb: String(m.turl).replace(/^http:\/\//, 'https://').slice(0, 2000),
          site: hostOf(m.purl || m.murl),
        });
        if (out.length >= 12) break;
      } catch (e) {}
    }
    return out;
  }

  let last = '', same = 0;
  function tick() {
    try { step(); } catch (e) {
      send({ kind: bing ? 'images' : 'web', error: "Couldn't read the search page", detail: String(e && e.message || e).slice(0, 200) });
    }
  }
  function step() {
    const waited = Date.now() - t0;
    if (bing) {
      const found = images();
      if (found.length >= 12 || (found.length && waited > 2500) || waited > 8000) {
        send({ kind: 'images', images: found });
        return;
      }
    } else {
      const found = results();
      const o = overview();
      const text = o ? o.text : '';
      if (text === last) same++; else { same = 0; last = text; }
      // An AI Overview writes itself out: wait until it stops changing.
      const settled = o ? same >= 2 : waited > 3000;
      if ((found.length && settled) || waited > 9000) {
        send({ kind: 'web', overview: o || snippet(), results: found });
        return;
      }
    }
    setTimeout(tick, 400);
  }
  tick();
})();
