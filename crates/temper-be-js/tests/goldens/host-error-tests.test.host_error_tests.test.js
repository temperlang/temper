import { endTest } from "@temperlang/core";
import { it } from "node:test";
import { hostFails, hostFailsTest } from "../host_error_tests.internal.js";
import { Test } from "@temperlang/std/testing";

it("host errors are panics", async function () {
  const test = new Test();
  let failure;
  try {
    function fn() {
      hostFails(1);
    }
    test.assertPanics(fn, "host error 1");
    function fn2() {
      hostFails(2);
    }
    test.assertPanics(fn2, "host error 2");
    function fn3() {
      hostFails(3);
    }
    test.assertPanics(fn3, "host error 3");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("host test failure is no panic", async function () {
  const test = new Test();
  let failure;
  try {
    function fn() {
      hostFailsTest();
    }
    test.assertPanics(fn);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});
