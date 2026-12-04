import * as fs from "node:fs";
import { dirname, resolve, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const root = fileURLToPath(new URL("../../", import.meta.url));
const read = (path) => fs.readFileSync(resolve(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const resources = {
  "excel/src/functions.html": "excel/src/functions.html",
  "excel/src/register.js": "excel/src/register.ts",
  "excel/generated/functions.json": "excel/generated/functions.json",
};
function shape(type) {
  const base = type.replaceAll("[]", "").trim();
  if (!["number", "boolean", "string", "Cell"].includes(base)) fail(`Unsupported type ${type}`);
  return {
    type: base === "Cell" ? "any" : base,
    dimensionality: type.includes("[][]") ? "matrix" : "scalar",
  };
}
function metadata() {
  const functions = [];
  for (const file of fs
    .readdirSync(resolve(root, "excel/src"))
    .filter((name) => name.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\): ([\w[\]]+)\s*\{/g,
    )) {
      const [, block, name, args, result] = match;
      if (!block.includes("@customfunction")) continue;
      const lines = block.split("\n").map((line) => line.replace(/^\s*\*?\s?/, "").trim());
      const id = lines.join("\n").match(/@customfunction\s+(\w+)/)?.[1];
      const firstTag = lines.findIndex((line) => line.startsWith("@"));
      const description = lines.slice(0, firstTag).join(" ").trim();
      if (!id || !description) fail(`${id ?? name}: missing description`);
      const parameters = args
        .split(",")
        .filter(Boolean)
        .map((arg) => {
          const [parameter, type] = arg.split(":").map((part) => part.trim());
          const text = lines
            .find((line) => line.startsWith(`@param ${parameter} `))
            ?.slice(parameter.length + 8)
            .trim();
          if (!text) fail(`${id}: @param ${parameter} missing text`);
          return { name: parameter, description: text, ...shape(type) };
        });
      if (functions.some((fn) => fn.id === id)) fail(`Duplicate function ${id}`);
      functions.push({ id, name: id, description, parameters, result: shape(result) });
    }
  }
  return { functions };
}
function functionsJson(check) {
  const value = metadata();
  const text = JSON.stringify(value, null, 2) + "\n";
  const file = "excel/generated/functions.json";
  if (check) {
    const old = fs.existsSync(resolve(root, file)) ? read(file).split("\n") : [];
    const lines = text.split("\n");
    const line = lines.findIndex((entry, index) => old[index] !== entry);
    if (line >= 0 || old.length !== lines.length) {
      const index = line < 0 ? lines.length : line;
      const id = [...lines.slice(0, index + 1)].reverse().find((entry) => entry.includes('"id":'));
      fail(`${id?.trim() ?? "functions.json"}: differs at line ${index + 1}`);
    }
  } else {
    fs.mkdirSync(resolve(root, "excel/generated"), { recursive: true });
    fs.writeFileSync(resolve(root, file), text);
  }
}
// Parse the manifest's XML subset; reject declarations other than the XML header.
function xmlTree(text) {
  const stack = [];
  let document;
  const tokens = text.match(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== text) fail("Malformed XML");
  for (const [index, token] of tokens.entries()) {
    if (token.startsWith("<!--") && !token.slice(4, -3).includes("--")) continue;
    if (index === 0 && /^<\?xml\s[^?]*\?>$/.test(token)) continue;
    if (!token.startsWith("<")) {
      if (
        (!stack.length && token.trim()) ||
        token.includes("]]>") ||
        /&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-f]+);)/i.test(token)
      )
        fail("Malformed XML text");
      if (stack.length) stack.at(-1).text += token;
    } else if (token.startsWith("</")) {
      if (!/^<\/[\w:.-]+\s*>$/.test(token) || stack.pop()?.tag !== token.slice(2, -1).trim())
        fail("Malformed XML closing tag");
    } else {
      // Attribute parsing below also checks that no unparsed material remains.
      const tag = token.match(/^<([A-Za-z_][\w:.-]*)/);
      if (!tag) fail("Malformed XML tag");
      const attrs = {};
      const tail = token.slice(tag[0].length).replace(/\/?\s*>$/, "");
      const rest = tail.replace(/\s+([\w:.-]+)\s*=\s*(["'])(.*?)\2/g, (_, key, quote, value) => {
        if (Object.hasOwn(attrs, key) || /[<&]/.test(value)) fail("Malformed XML attribute");
        attrs[key] = value;
        return "";
      });
      if (rest.trim()) fail("Malformed XML attributes");
      const node = { tag: tag[1], attrs, text: "", children: [] };
      if (stack.length) stack.at(-1).children.push(node);
      else if (document) fail("Multiple XML roots");
      else document = node;
      if (!token.endsWith("/>")) stack.push(node);
    }
  }
  if (stack.length || !document) fail("Incomplete XML");
  return document;
}
function checkManifest() {
  const tree = xmlTree(read("excel/manifest.xml"));
  const nodes = [];
  const visit = (node) => {
    nodes.push(node);
    node.children.forEach(visit);
  };
  visit(tree);
  const named = (tag) => nodes.find((node) => node.tag === tag);
  if (!/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i.test(named("Id")?.text.trim() ?? ""))
    fail("Manifest Id must be a GUID");
  if (named("Version")?.text.trim() !== JSON.parse(read("excel/package.json")).version + ".0")
    fail("Manifest Version differs from package.json");
  const strings = nodes.filter((node) => node.tag === "bt:String");
  const namespace = strings.find((node) => node.attrs.id === named("Namespace")?.attrs.resid);
  if (namespace?.attrs.DefaultValue !== "KNOTS") fail("Manifest namespace must be KNOTS");
  for (const node of nodes) {
    if (node.attrs.resid && !nodes.some((entry) => entry.attrs.id === node.attrs.resid))
      fail(`Missing resource ${node.attrs.resid}`);
    if (["bt:Url", "SourceLocation"].includes(node.tag) && node.attrs.DefaultValue) {
      const value = node.attrs.DefaultValue;
      const url = new URL(value);
      const path = url.pathname.slice(1);
      if (
        url.origin !== "https://localhost:3000" ||
        !resources[path] ||
        !fs.existsSync(resolve(root, resources[path]))
      )
        fail(`Missing build resource ${value}`);
    }
  }
}
function build(out) {
  checkManifest();
  functionsJson(true);
  const target = resolve(out);
  const result = spawnSync(
    "tsc",
    ["-p", resolve(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", target],
    { stdio: "inherit" },
  );
  if (result.error) throw result.error;
  if (result.status !== 0) fail("tsc failed");
  const copy = (from, to = from) => {
    fs.mkdirSync(dirname(resolve(target, to)), { recursive: true });
    fs.copyFileSync(resolve(root, from), resolve(target, to));
  };
  for (const path of [
    "wasm/js/knots.js",
    "wasm/js/package.json",
    "excel/package.json",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ])
    copy(path);
  const wasm = "target/wasm/ricemath_knots_wasm.wasm";
  if (fs.existsSync(resolve(root, wasm))) copy(wasm, "excel/src/ricemath_knots_wasm.wasm");
  else console.log("SKIPPED: ricemath_knots_wasm.wasm is not built");
  for (const path of Object.keys(resources))
    if (!fs.existsSync(resolve(target, path))) fail(`Missing manifest file ${path}`);
  console.log(`Built ${relative(root, target)}`);
}
try {
  const [command, option, extra] = process.argv.slice(2);
  if (extra) fail("Too many arguments");
  if (command === "functions-json" && (!option || option === "--check"))
    functionsJson(option === "--check");
  else if (command === "check-manifest" && !option) checkManifest();
  else if (command === "build" && option) build(option);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
