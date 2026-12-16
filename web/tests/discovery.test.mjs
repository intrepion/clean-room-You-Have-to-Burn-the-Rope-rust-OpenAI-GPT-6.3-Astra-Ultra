import assert from "node:assert/strict";
import { createServer } from "node:http";
import { once } from "node:events";
import test from "node:test";
import { online } from "../src/discovery.ts";

test("discovery accepts a bounded version 1 response and ignores oversized replies", async (t) => {
  let body = '{"apiVersion":1}'.padEnd(4096);
  let status = 200;
  const server = createServer((req, res) => {
    assert.equal(req.url, "/bellwake.v1.GameService/GetCapabilities");
    assert.equal(req.method, "POST");
    assert.equal(req.headers["connect-protocol-version"], "1");
    res.writeHead(status, { "Content-Type": "application/json" });
    res.write(body);
    res.end();
  });
  server.listen(0, "127.0.0.1");
  t.after(() => server.close());
  await once(server, "listening");
  const base = "http://127.0.0.1:" + server.address().port + "/";
  assert.equal(await online(base), true);
  body += " ";
  assert.equal(await online(base), false);
  body = '{"apiVersion":1.9}';
  assert.equal(await online(base), false);
  body = "invalid JSON";
  assert.equal(await online(base), false);
  body = '{"apiVersion":1}';
  status = 503;
  assert.equal(await online(base), false);
  status = 204;
  assert.equal(await online(base), false);
});
