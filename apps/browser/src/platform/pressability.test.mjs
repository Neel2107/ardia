import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { test } from "node:test";

const require = createRequire(import.meta.url);
const file = require.resolve("react-native-macos/Libraries/Pressability/Pressability.js");
const { code } = require("@babel/core").transformFileSync(file, {
  babelrc: false,
  configFile: false,
  plugins: ["babel-plugin-syntax-hermes-parser", "@babel/plugin-transform-flow-strip-types", "@babel/plugin-transform-modules-commonjs"].map((p) => require.resolve(p)),
});
const imports = {
  "../ReactNative/ReactNativeFeatureFlags": { shouldPressibilityUseW3CPointerEventsForHover: () => false },
  "../Utilities/Platform": { OS: "macos" },
  "../StyleSheet/Rect": { normalizeRect: (rect) => rect },
  invariant: assert.ok,
};
const exports = {};
new Function("require", "exports", code)((id) => imports[id] ?? {}, exports);
const Pressability = exports.default;

function button() {
  const measurements = [];
  const currentTarget = { measure: (callback) => measurements.push(callback) };
  const event = (pageX) => ({ currentTarget, persist() {}, nativeEvent: { pageX, pageY: 21, button: 0 } });
  const presses = [];
  const handlers = new Pressability({ onPress: (e) => presses.push(e.nativeEvent.pageX) }).getEventHandlers();
  function takeMeasurements() {
    const callbacks = measurements.splice(0);
    assert.ok(callbacks.length);
    return (x) => {
      for (const done of callbacks) done(0, 0, 32, 32, x - 16, 5);
    };
  }
  return {
    down: (x) => handlers.onResponderGrant(event(x)),
    move: (x) => handlers.onResponderMove(event(x)),
    up: (x) => handlers.onResponderRelease(event(x)),
    measure: (x) => takeMeasurements()(x),
    takeMeasurements,
    presses,
  };
}

test("a one-point move before the new tab button is measured uses its new position", () => {
  const plus = button();
  plus.down(497);
  plus.measure(497);
  plus.up(497);
  plus.down(674);
  plus.move(675);
  plus.measure(674);
  plus.up(675);
  assert.deepEqual(plus.presses, [497, 675]);
});

test("dragging away from a measured button still cancels the press", () => {
  const plus = button();
  plus.down(497);
  plus.measure(497);
  plus.move(600);
  plus.up(600);
  assert.deepEqual(plus.presses, []);
});

test("a drag away before measurement cancels the press when the current bounds arrive", () => {
  const plus = button();
  plus.down(497);
  plus.move(600);
  plus.measure(497);
  plus.up(600);
  assert.deepEqual(plus.presses, []);
});

test("a late measurement from a released press cannot decide the next click", () => {
  const plus = button();
  plus.down(497);
  const previous = plus.takeMeasurements();
  plus.up(497);
  plus.down(674);
  previous(497);
  plus.move(675);
  plus.measure(674);
  plus.up(675);
  assert.deepEqual(plus.presses, [497, 675]);
});
