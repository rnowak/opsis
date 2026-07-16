/**
 * fetch.mjs — Shared proxy-aware HTTPS fetching for opsis sync scripts.
 *
 * Respects https_proxy / http_proxy env vars for corporate proxies.
 * Follows redirects automatically.
 */

import http from "node:http";
import https from "node:https";

const PROXY_URL =
  process.env.https_proxy ||
  process.env.HTTPS_PROXY ||
  process.env.http_proxy ||
  process.env.HTTP_PROXY ||
  null;

export function httpsGet(url) {
  return new Promise((resolve, reject) => {
    const target = new URL(url);

    function doRequest(options) {
      https
        .get(options, (res) => {
          if (res.statusCode >= 300 && res.statusCode < 400 && res.headers.location) {
            httpsGet(res.headers.location).then(resolve, reject);
            return;
          }
          if (res.statusCode !== 200) {
            reject(new Error(`HTTP ${res.statusCode} fetching ${url}`));
            return;
          }
          let data = "";
          res.on("data", (chunk) => (data += chunk));
          res.on("end", () => resolve(data));
          res.on("error", reject);
        })
        .on("error", reject);
    }

    if (PROXY_URL) {
      const proxy = new URL(PROXY_URL);
      const connectReq = http.request({
        host: proxy.hostname,
        port: proxy.port || 8080,
        method: "CONNECT",
        path: `${target.hostname}:443`,
      });
      connectReq.on("connect", (_res, socket) => {
        doRequest({
          hostname: target.hostname,
          path: target.pathname + target.search,
          agent: new https.Agent({ socket }),
          headers: { "User-Agent": "opsis-sync" },
        });
      });
      connectReq.on("error", reject);
      connectReq.end();
    } else {
      doRequest({
        hostname: target.hostname,
        path: target.pathname + target.search,
        headers: { "User-Agent": "opsis-sync" },
      });
    }
  });
}

/** Build a raw.githubusercontent.com URL */
export function rawUrl(repo, ref, filePath) {
  return `https://raw.githubusercontent.com/${repo}/${ref}/${filePath}`;
}
