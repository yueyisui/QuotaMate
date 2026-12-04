import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import ts from "typescript";

const { outputText } = ts.transpileModule(
  readFileSync(new URL("../src/services/windowGesture.ts", import.meta.url), "utf8"),
  { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2020 } },
);
const { createWindowGesture } = await import(`data:text/javascript;base64,${Buffer.from(outputText).toString("base64")}`);
const pointer = (changes = {}) => ({ pointerId: 1, button: 0, buttons: 1, clientX: 10, clientY: 10, ...changes });

function fixture(drag = () => Promise.resolve()) {
  const events = [];
  let enabled = true;
  let draggable = true;
  let captured = null;
  const target = {
    setPointerCapture(id) { captured = id; events.push("capture"); },
    hasPointerCapture(id) { return captured === id; },
    releasePointerCapture() { captured = null; events.push("release"); },
  };
  const gesture = createWindowGesture({
    enabled: () => enabled, draggable: () => draggable,
    startDragging: () => { events.push("drag"); return drag(); },
    onClick: () => events.push("click"), onDragError: () => events.push("error"),
  });
  return { gesture, target, events, setEnabled(value) { enabled = value; }, setDraggable(value) { draggable = value; } };
}

test("a short press clicks once and always releases pointer capture", () => {
  const f = fixture();
  assert.equal(f.gesture.down(pointer(), f.target), true);
  f.gesture.up(pointer({ buttons: 0, clientX: 12 }));
  f.gesture.up(pointer({ buttons: 0 }));
  assert.deepEqual(f.events, ["capture", "release", "click"]);
});

test("movement starts native drag directly after releasing capture and never clicks", () => {
  const f = fixture();
  f.gesture.down(pointer(), f.target);
  // Pointer move reports button=-1 while buttons=1 means left is still held.
  f.gesture.move(pointer({ button: -1, clientX: 14 }));
  f.gesture.up(pointer({ clientX: 14, buttons: 0 }));
  assert.deepEqual(f.events, ["capture", "release", "drag"]);
});

test("the explicit handle starts native drag on pointerdown without a timer", () => {
  const f = fixture();
  assert.equal(f.gesture.dragHandle(pointer()), true);
  assert.deepEqual(f.events, ["drag"]);
});

test("locked windows keep click but do not drag from the surface or handle", () => {
  const f = fixture();
  f.setDraggable(false);
  f.gesture.down(pointer(), f.target);
  f.gesture.up(pointer({ buttons: 0 }));
  assert.equal(f.gesture.dragHandle(pointer()), false);
  f.gesture.down(pointer(), f.target);
  f.gesture.move(pointer({ clientX: 40 }));
  f.gesture.up(pointer({ clientX: 40, buttons: 0 }));
  assert.equal(f.events.filter(e => e === "click").length, 1);
  assert.equal(f.events.includes("drag"), false);
});

test("cancel, lost release and disabled state cannot leave a delayed drag or click", async () => {
  for (const finish of [f => f.gesture.cancel(), f => f.gesture.move(pointer({ buttons: 0 })), f => { f.setEnabled(false); f.gesture.move(pointer({ clientX: 20 })); }]) {
    const f = fixture();
    f.gesture.down(pointer(), f.target);
    finish(f);
    f.gesture.up(pointer({ buttons: 0 }));
    await new Promise(resolve => setTimeout(resolve, 190));
    assert.deepEqual(f.events, ["capture", "release"]);
  }
});

test("native rejection reports failure and permits a later successful drag", async () => {
  let attempts = 0;
  const f = fixture(() => ++attempts === 1 ? Promise.reject(new Error("synthetic")) : Promise.resolve());
  f.gesture.dragHandle(pointer());
  await new Promise(resolve => setImmediate(resolve));
  f.gesture.dragHandle(pointer());
  await new Promise(resolve => setImmediate(resolve));
  assert.deepEqual(f.events, ["drag", "error", "drag"]);
});

test("a late native failure after disposal cannot update an unmounted window", async () => {
  let reject;
  const f = fixture(() => new Promise((_, fail) => { reject = fail; }));
  f.gesture.dragHandle(pointer());
  f.gesture.dispose();
  reject(new Error("synthetic"));
  await new Promise(resolve => setImmediate(resolve));
  assert.deepEqual(f.events, ["drag"]);
  f.gesture.activate();
  f.gesture.down(pointer(), f.target);
  f.gesture.up(pointer({ buttons: 0 }));
  assert.deepEqual(f.events, ["drag", "capture", "release", "click"]);
});

test("right buttons and unrelated pointers cannot initiate or complete gestures", () => {
  const f = fixture();
  assert.equal(f.gesture.down(pointer({ button: 2 }), f.target), false);
  assert.equal(f.gesture.dragHandle(pointer({ button: 2 })), false);
  f.gesture.down(pointer(), f.target);
  f.gesture.move(pointer({ pointerId: 2, clientX: 50 }));
  f.gesture.up(pointer({ pointerId: 2, buttons: 0 }));
  f.gesture.up(pointer({ button: 2, buttons: 1 }));
  f.gesture.up(pointer({ buttons: 0 }));
  assert.deepEqual(f.events, ["capture", "release", "click"]);
});
