// THROWAWAY PROTOTYPE SERVER — no production behavior belongs here.
import { createServer } from "node:http";
import { readFile, stat } from "node:fs/promises";
import { extname, join, normalize } from "node:path";

const root = process.cwd();
const port = Number(process.env.PROTOTYPE_PORT || 4173);
const route = "/prototype/agent-show/";
const mime = {
  ".html": "text/html; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".svg": "image/svg+xml",
};

const server = createServer(async (request, response) => {
  try {
    const url = new URL(request.url || "/", `http://${request.headers.host}`);
    const requested = url.pathname === "/" ? `${route}index.html` : url.pathname;
    const relative = normalize(requested.replace(/^[/\\]+/, ""));
    const filePath = join(root, relative);

    if (!filePath.startsWith(root)) {
      response.writeHead(403);
      response.end("Forbidden");
      return;
    }

    const fileStat = await stat(filePath);
    const finalPath = fileStat.isDirectory() ? join(filePath, "index.html") : filePath;
    const body = await readFile(finalPath);
    response.writeHead(200, {
      "Content-Type": mime[extname(finalPath)] || "application/octet-stream",
      "Cache-Control": "no-store",
    });
    response.end(body);
  } catch {
    response.writeHead(404, { "Content-Type": "text/plain; charset=utf-8" });
    response.end("Prototype route not found.");
  }
});

server.listen(port, "127.0.0.1", () => {
  console.log("\nAgent Show — THROWAWAY UI PROTOTYPE");
  console.log(`Open: http://127.0.0.1:${port}${route}?variant=A`);
  console.log("Variants: A / B / C · use the floating switcher or arrow keys");
  console.log("Stop: Ctrl+C\n");
});
