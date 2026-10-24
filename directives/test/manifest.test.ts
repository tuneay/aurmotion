// A directive set loads with its headers, hashes the same twice, and the checks catch what the
// versioning rules forbid: a stale pin, a missing pin, a layer in the wrong folder.
import assert from "node:assert/strict";
import { test } from "node:test";
import { actorId, checkSet, loadSet, parseHeader } from "@atelier/directives/ci";

const fixtures = new URL("../fixtures/", import.meta.url);

test("a set loads in path order with its headers and one hash", async () => {
  const set = await loadSet(new URL("set-ok/", fixtures));
  assert.deepEqual(
    set.files.map((f) => f.path),
    ["constitution.md", "craft/motion.md", "roles/director.md"],
  );
  const director = set.files[2];
  assert.ok(director !== undefined);
  assert.deepEqual(director.header, {
    id: "director",
    layer: 3,
    version: 3,
    owner: "founder",
    source: "docs/mimari.md §3.1",
    requires: [
      { id: "constitution", version: 2 },
      { id: "craft-motion", version: 1 },
    ],
  });
  assert.equal(actorId(director), "director@3");
  assert.deepEqual(checkSet(set), []);
  const again = await loadSet(new URL("set-ok/", fixtures));
  assert.equal(again.hash, set.hash);
  assert.match(set.hash, /^[0-9a-f]{64}$/);
});

test("a stale pin is a problem that names the bump", async () => {
  const set = await loadSet(new URL("set-stale/", fixtures));
  assert.deepEqual(checkSet(set), [
    "roles/director.md: pins `constitution@1`, but it is at 2; re-evaluate and bump",
  ]);
});

test("the header grammar is strict", () => {
  const header = (lines: string[]) => parseHeader(`---\n${lines.join("\n")}\n---\nbody\n`, "x.md");
  const ok = header(["id: critic", "layer: 3", "version: 1", "owner: founder", "source: s"]);
  assert.equal(ok.header.id, "critic");
  assert.equal(ok.body, "body\n");
  assert.deepEqual(ok.header.requires, []);
  assert.throws(
    () => header(["id: Critic", "layer: 3", "version: 1", "owner: o", "source: s"]),
    /not a directive id/,
  );
  assert.throws(
    () => header(["id: critic", "layer: 3", "version: 0", "owner: o", "source: s"]),
    /positive integer/,
  );
  assert.throws(
    () => header(["id: critic", "layer: 3", "version: 1", "owner: o"]),
    /needs `source`/,
  );
  assert.throws(
    () => header(["id: critic", "layer: 3", "version: 1", "owner: o", "source: s", "tone: calm"]),
    /unknown front matter key/,
  );
  assert.throws(
    () =>
      header([
        "id: critic",
        "layer: 3",
        "version: 1",
        "owner: o",
        "source: s",
        "requires: constitution",
      ]),
    /not `id@version`/,
  );
  assert.throws(() => parseHeader("# no front matter\n", "x.md"), /starts with a/);
});

test("the checks see a missing pin and a layer in the wrong folder", async () => {
  const set = await loadSet(new URL("set-ok/", fixtures));
  const [constitution, craft, director] = set.files;
  assert.ok(constitution !== undefined && craft !== undefined && director !== undefined);
  const unpinned = {
    ...set,
    files: [constitution, craft, { ...director, header: { ...director.header, requires: [] } }],
  };
  assert.deepEqual(checkSet(unpinned), [
    "roles/director.md: a role pins every lower directive; `constitution` is missing",
    "roles/director.md: a role pins every lower directive; `craft-motion` is missing",
  ]);
  const misplaced = {
    ...set,
    files: [constitution, { ...craft, header: { ...craft.header, layer: 3 } }, director],
  };
  assert.deepEqual(checkSet(misplaced), [
    "craft/motion.md: layer 3, but craft is layer 2",
    "roles/director.md: pins `craft-motion`, which is not a lower layer",
  ]);
});
