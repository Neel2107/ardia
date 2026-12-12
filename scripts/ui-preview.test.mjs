import assert from "node:assert/strict";
import test from "node:test";
import { rebuildLoop } from "./ui-preview.mjs";

test("a failed build keeps the last preview until its replacement is built and it has exited", async () => {
  const events = [];
  const builds = ["first", undefined, "next"];
  const exiting = Promise.withResolvers();
  const stopped = Promise.withResolvers();
  const loop = rebuildLoop(() => builds.shift(), (name) => {
    events.push(name);
    return {
      async stop() {
        events.push("stop " + name);
        exiting.resolve();
        await stopped.promise;
      },
    };
  });
  await loop.rebuild();
  await loop.rebuild();
  assert.deepEqual(events, ["first"]);
  const next = loop.rebuild();
  await exiting.promise;
  assert.deepEqual(events, ["first", "stop first"]);
  stopped.resolve();
  await next;
  await loop.close();
  assert.deepEqual(events, ["first", "stop first", "next", "stop next"]);
});

test("edits during a build cause one follow-up build and never launch the stale binary", async () => {
  let count = 0;
  const first = Promise.withResolvers();
  const launches = [];
  const loop = rebuildLoop(() => ++count === 1 ? first.promise : "new", (name) => launches.push(name));
  const pending = loop.rebuild();
  loop.rebuild();
  loop.rebuild();
  assert.equal(count, 1);
  first.resolve("old");
  await pending;
  assert.equal(count, 2);
  assert.deepEqual(launches, ["new"]);
});

test("closing during a build prevents a late launch", async () => {
  const build = Promise.withResolvers();
  const loop = rebuildLoop(() => build.promise, () => assert.fail("launched after shutdown"));
  loop.rebuild();
  const closed = loop.close();
  build.resolve("binary");
  await closed;
});
