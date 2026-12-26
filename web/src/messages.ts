import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const literals = (text: string, before: RegExp) =>
  [...text.matchAll(new RegExp(`(?:${before.source})"((?:[^"\\\\]|\\\\.)*)"`, "g"))].map((m) => JSON.parse(`"${m[1]}"`) as string);

/** Every English string the page can show from its own code or the server's (test only). */
export function allMessages(web: string): string[] {
  const src = join(web, "src");
  const own = readdirSync(src)
    .filter((f) => /\.tsx?$/.test(f) && !/test|messages/.test(f))
    .flatMap((f) => literals(readFileSync(join(src, f), "utf8"), /(?:\bt|\bmsg)\(\s*|message: /));
  const server = join(web, "../server/src");
  const api = ["mod", "guard", "actions", "views", "media"].flatMap((f) => {
    const text = readFileSync(join(server, `api/${f}.rs`), "utf8")
      .split("#[cfg(test)]")[0]!
      .replace(/^\s*\/\/.*$/gm, "")
      .replace(/\\\n\s*/g, "");
    // A message is a sentence: a capital letter and a space. The AppleScript line is not one.
    return literals(text, /(?<!b)/).filter((s) => /^(\{\w+\} )?[A-Z][^/]* /.test(s) && !s.startsWith("POSIX"));
  });
  const stages = readFileSync(join(server, "creator/progress.rs"), "utf8")
    .split("pub struct Progress")[0]!
    .matchAll(/^ {4}"(.+)",$/gm);
  return [...new Set([...own, ...api, ...[...stages].map((m) => m[1]!)])].sort();
}
