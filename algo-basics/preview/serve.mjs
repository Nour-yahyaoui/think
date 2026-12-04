/* Static UI preview server — NOT the Rust app.
   Serves preview/index.html plus algo-basics/static so the exact CSS/JS the
   axum server serves can be reviewed in a browser without a Rust toolchain. */
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join, normalize, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { dirname } from "node:path";

const HERE = dirname(fileURLToPath(import.meta.url));
const STATIC_DIR = join(HERE, "..", "static");

const TYPES = {
  ".html": "text/html; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".woff2": "font/woff2",
  ".json": "application/json",
};

const safeJoin = (base, rel) => {
  const cleaned = normalize(rel).replace(/^(\.\.(\/|\\|$))+/, "").replace(/^([\\/])+/, "");
  const full = join(base, cleaned);
  if (!full.startsWith(base + sep) && full !== base) throw new Error("path escape");
  return full;
};

createServer(async (req, res) => {
  try {
    let p = decodeURIComponent(new URL(req.url, "http://x").pathname);
    if (p === "/") p = "/index.html";
    const file = p.startsWith("/static/")
      ? safeJoin(STATIC_DIR, p.slice("/static/".length))
      : safeJoin(HERE, p);
    const data = await readFile(file);
    res.writeHead(200, {
      "content-type": TYPES[extname(file).toLowerCase()] || "application/octet-stream",
      "x-content-type-options": "nosniff",
    });
    res.end(data);
  } catch {
    res.writeHead(404, { "content-type": "text/plain; charset=utf-8" });
    res.end("not found");
  }
}).listen(4173, "0.0.0.0", () => {
  console.log("Algo Basics — static UI preview (not the Rust server) on http://0.0.0.0:4173");
});
