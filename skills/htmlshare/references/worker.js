// htmlshare Worker — serves shared HTML from KV at <configured-domain>/<slug>
// Binding: KV namespace `SHARE`
//
// Storage convention (written by the htmlshare CLI):
//   key = "<slug>/<relpath>"   e.g. "20260531-report-a7f3/index.html"
//   metadata = { ct: "text/html; charset=utf-8", public: false, title, created }
//   single-file uploads are stored as "<slug>/index.html"
//   --expire sets KV expiration_ttl, so expired keys simply vanish (→ 404)

const SECURITY_HEADERS = {
  "X-Content-Type-Options": "nosniff",
};

function withNoindex(h, isPublic) {
  if (!isPublic) h.set("X-Robots-Tag", "noindex, nofollow, noarchive");
  return h;
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    let path = decodeURIComponent(url.pathname).replace(/^\/+/, "");

    // robots.txt — ALLOW crawling on purpose.
    // Privacy is enforced per-page via `X-Robots-Tag: noindex` (default).
    // noindex only works if crawlers are allowed to fetch the page and read it;
    // a robots.txt Disallow would paradoxically let bare URLs get indexed if linked.
    // --public pages omit noindex and thus become eligible for search indexing.
    if (path === "robots.txt") {
      return new Response("User-agent: *\nDisallow:\n", {
        headers: { "Content-Type": "text/plain", ...SECURITY_HEADERS },
      });
    }

    // root: nothing to list (unlisted by design)
    if (path === "") {
      return new Response("htmlshare", {
        status: 200,
        headers: withNoindex(
          new Headers({ "Content-Type": "text/plain", ...SECURITY_HEADERS }),
          false,
        ),
      });
    }

    // Resolve candidate KV keys.
    // /<slug>            -> <slug>/index.html
    // /<slug>/           -> <slug>/index.html
    // /<slug>/foo.css    -> <slug>/foo.css  (asset, exact)
    // /<slug>/sub        -> <slug>/sub/index.html (rare)
    const candidates = [];
    if (path.endsWith("/")) {
      candidates.push(path + "index.html");
    } else {
      const last = path.split("/").pop();
      if (last.includes(".")) {
        candidates.push(path); // looks like a file
      } else {
        candidates.push(path + "/index.html");
        candidates.push(path); // fallback: stored as exact key
      }
    }

    for (const key of candidates) {
      const res = await env.SHARE.getWithMetadata(key, { type: "arrayBuffer" });
      if (res && res.value) {
        const meta = res.metadata || {};
        const headers = new Headers(SECURITY_HEADERS);
        headers.set("Content-Type", meta.ct || guessType(key));
        headers.set("Cache-Control", "public, max-age=60");
        withNoindex(headers, !!meta.public);
        return new Response(res.value, { status: 200, headers });
      }
    }

    return new Response(notFound(), {
      status: 404,
      headers: withNoindex(
        new Headers({
          "Content-Type": "text/html; charset=utf-8",
          ...SECURITY_HEADERS,
        }),
        false,
      ),
    });
  },
};

function guessType(key) {
  const ext = key.split(".").pop().toLowerCase();
  const m = {
    html: "text/html; charset=utf-8",
    htm: "text/html; charset=utf-8",
    css: "text/css; charset=utf-8",
    js: "text/javascript; charset=utf-8",
    json: "application/json",
    svg: "image/svg+xml",
    png: "image/png",
    jpg: "image/jpeg",
    jpeg: "image/jpeg",
    gif: "image/gif",
    webp: "image/webp",
    ico: "image/x-icon",
    txt: "text/plain; charset=utf-8",
    pdf: "application/pdf",
    woff2: "font/woff2",
    woff: "font/woff",
  };
  return m[ext] || "application/octet-stream";
}

function notFound() {
  return `<!DOCTYPE html><html lang="en"><head><meta charset="UTF-8">
<meta name="robots" content="noindex"><title>404</title>
<style>body{font-family:-apple-system,Inter,sans-serif;display:flex;height:100vh;margin:0;align-items:center;justify-content:center;color:#666}</style>
</head><body><div><h1 style="margin:0;font-size:48px;color:#000">404</h1>
<p>This share does not exist or has expired.</p></div></body></html>`;
}
