# Functional Test Matrix

| Test | Cpp | Cppv | Csharp | Interp | Java | Java8 | Js | Lua | Mypyc | Py | Rust |
| ---- | --- | ---- | ------ | ------ | ---- | ----- | --- | --- | ----- | --- | ---- |
| [AlgosFibonacci][] | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [AlgosHelloFromClassToTop][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [AlgosHelloWorld][] | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [AlgosHelloWorldObject][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [AlgosMyersDiff][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [CastsAsExpr][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [CastsGenericIs][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [CastsSpecific][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ClassesAngleCall][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ClassesCallOverrideFromSubtype][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ClassesDirectGetter][] | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ClassesGetterConstness][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ClassesInheritedGetter][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ClassesObjectLiterals][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ClassesPrivateMethod][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ClassesPropertyOrder][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ClassesSetters][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ClassesStaticProperties][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ClassesStaticPropertiesScope][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ClassesWriteBackThroughField][] | ❌<sup>[539][]</sup> | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ControlFlowActorRun][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ControlFlowAsync][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ❌<sup>[144][]</sup> | ✅ | ✅ | ✅ |
| [ControlFlowAsyncBrokenEarly][] | ❌<sup>[520][]</sup> | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ❌<sup>[144][]</sup> | ✅ | ✅ | ✅ |
| [ControlFlowAsyncTopLevelComplete][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ❌<sup>[144][]</sup> | ✅ | ✅ | ✅ |
| [ControlFlowAsyncWaiters][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ❌<sup>[144][]</sup> | ✅ | ✅ | ✅ |
| [ControlFlowAwaitInLoop][] | ❌<sup>[520][]</sup> | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ❌<sup>[144][]</sup> | ✅ | ✅ | ✅ |
| [ControlFlowBubble][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ControlFlowForOfFolded][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ControlFlowIfReturn][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ControlFlowLoopReenterable][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ControlFlowLoops][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [FunctionsAsValues][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [FunctionsConnected][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [FunctionsConstructorCallbacks][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [FunctionsDefaulting][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [FunctionsLocals][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [FunctionsNamedArgs][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [FunctionsSimpleLocals][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ImportsFunctions][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ImportsTypes][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [ImportsValues][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [InterfacesEmpty][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [InterfacesGenericDefault][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [InterfacesPropertyMembers][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [InterfacesPureVirtual][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [NamesNonascii][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ❌<sup>[228][]</sup> | ✅ | ✅ | ✅ |
| [RegexCodeSets][] | ❌<sup>[198][]</sup> | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ❌<sup>[166][]</sup> | ✅ | ✅ | ✅ |
| [RegexMatch][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [RegexZeroAdvance][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ❌<sup>[166][]</sup> | ✅ | ✅ | ✅ |
| [RegressionMinimalRepro][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [SemanticsBroken][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [SemanticsConstness][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [SemanticsMutuallyReferencingTypes][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [SemanticsTypeCheckedLocals][] | ❌<sup>[58][]</sup> | ❌<sup>[198][]</sup> | ❌<sup>[58][]</sup> | ✅ | ❌<sup>[58][]</sup> | ❌<sup>[58][]</sup> | ✅ | ✅ | ✅ | ✅ | ❌<sup>[58][]</sup> |
| [TestingAsserts][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesConnected][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesDate][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesDenseBitVector][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesDeque][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesFloatBasics][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesFloatOps][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesIntBasics][] | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesIntLimits][] | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesIntShifty][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesJsonSyntaxTree][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesListEmpty][] | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesListLongLiteral][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesListOperations][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesListReduce][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesListSorting][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesMap][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesNetresponse][] | ❌<sup>[198][], [214][]</sup> | ❌<sup>[198][]</sup> | ✅ | ❌<sup>[214][]</sup> | ✅ | ✅ | ✅ | ❌<sup>[214][]</sup> | ✅ | ✅ | ✅ |
| [TypesNetresponseNotFound][] | ❌<sup>[214][]</sup> | ❌<sup>[198][]</sup> | ✅ | ❌<sup>[214][]</sup> | ✅ | ✅ | ✅ | ❌<sup>[214][]</sup> | ✅ | ✅ | ✅ |
| [TypesStringBuild][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesStringIndices][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesStringIsEmpty][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| [TypesStringRead][] | ✅ | ❌<sup>[198][]</sup> | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |

[144]: https://github.com/temperlang/temper/issues/144
[166]: https://github.com/temperlang/temper/issues/166
[198]: https://github.com/temperlang/temper/issues/198
[214]: https://github.com/temperlang/temper/issues/214
[228]: https://github.com/temperlang/temper/issues/228
[520]: https://github.com/temperlang/temper/issues/520
[539]: https://github.com/temperlang/temper/issues/539
[58]: https://github.com/temperlang/temper/issues/58
[AlgosFibonacci]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/algos/fibonacci/fibonacci.temper.md
[AlgosHelloFromClassToTop]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/algos/hello-from-class-to-top/hello-from-class-to-top.temper.md
[AlgosHelloWorld]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/algos/hello-world/hello-world.temper.md
[AlgosHelloWorldObject]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/algos/hello-world-object/hello-world-object.temper.md
[AlgosMyersDiff]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/algos/myers-diff/myers-diff.temper.md
[CastsAsExpr]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/casts/as-expr/as-expr.temper.md
[CastsGenericIs]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/casts/generic-is/generic-is.temper.md
[CastsSpecific]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/casts/specific/specific.temper.md
[ClassesAngleCall]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/classes/angle-call/angle-call.temper.md
[ClassesCallOverrideFromSubtype]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/classes/call-override-from-subtype/call-override-from-subtype.temper.md
[ClassesDirectGetter]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/classes/direct-getter/direct-getter.temper.md
[ClassesGetterConstness]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/classes/getter-constness/getter-constness.temper.md
[ClassesInheritedGetter]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/classes/inherited-getter/inherited-getter.temper.md
[ClassesObjectLiterals]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/classes/object-literals/object-literals.temper.md
[ClassesPrivateMethod]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/classes/private-method/private-method.temper.md
[ClassesPropertyOrder]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/classes/property-order/property-order.temper.md
[ClassesSetters]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/classes/setters/setters.temper.md
[ClassesStaticProperties]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/classes/static-properties/static-properties.temper.md
[ClassesStaticPropertiesScope]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/classes/static-properties-scope/static-properties-scope.temper.md
[ClassesWriteBackThroughField]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/classes/write-back-through-field/write-back-through-field.temper.md
[ControlFlowActorRun]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/control-flow/actor-run/actor-run.temper.md
[ControlFlowAsync]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/control-flow/async/async.temper.md
[ControlFlowAsyncBrokenEarly]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/control-flow/async-broken-early/async-broken-early.temper.md
[ControlFlowAsyncTopLevelComplete]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/control-flow/async-top-level-complete/async-top-level-complete.temper.md
[ControlFlowAsyncWaiters]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/control-flow/async-waiters/async-waiters.temper.md
[ControlFlowAwaitInLoop]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/control-flow/await-in-loop/await-in-loop.temper.md
[ControlFlowBubble]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/control-flow/bubble/bubble.temper.md
[ControlFlowForOfFolded]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/control-flow/for-of-folded/for-of-folded.temper.md
[ControlFlowIfReturn]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/control-flow/if-return/if-return.temper.md
[ControlFlowLoopReenterable]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/control-flow/loop-reenterable/loop-reenterable.temper.md
[ControlFlowLoops]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/control-flow/loops/loops.temper.md
[FunctionsAsValues]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/functions/as-values/as-values.temper.md
[FunctionsConnected]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/functions/connected/connected.temper.md
[FunctionsConstructorCallbacks]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/functions/constructor-callbacks/constructor-callbacks.temper.md
[FunctionsDefaulting]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/functions/defaulting/defaulting.temper.md
[FunctionsLocals]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/functions/locals/locals.temper.md
[FunctionsNamedArgs]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/functions/named-args/named-args.temper.md
[FunctionsSimpleLocals]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/functions/simple-locals/simple-locals.temper.md
[ImportsFunctions]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/imports/functions/functions.temper.md
[ImportsTypes]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/imports/types/types.temper.md
[ImportsValues]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/imports/values/values.temper.md
[InterfacesEmpty]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/interfaces/empty/empty.temper.md
[InterfacesGenericDefault]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/interfaces/generic-default/generic-default.temper.md
[InterfacesPropertyMembers]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/interfaces/property-members/property-members.temper.md
[InterfacesPureVirtual]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/interfaces/pure-virtual/pure-virtual.temper.md
[NamesNonascii]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/names/nonascii/nonascii.temper.md
[RegexCodeSets]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/regex/code-sets/code-sets.temper.md
[RegexMatch]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/regex/match/match.temper.md
[RegexZeroAdvance]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/regex/zero-advance/zero-advance.temper.md
[RegressionMinimalRepro]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/regression/minimal-repro/minimal-repro.temper.md
[SemanticsBroken]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/semantics/broken/broken.temper.md
[SemanticsConstness]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/semantics/constness/constness.temper.md
[SemanticsMutuallyReferencingTypes]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/semantics/mutually-referencing-types/mutually-referencing-types.temper.md
[SemanticsTypeCheckedLocals]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/semantics/type-checked-locals/type-checked-locals.temper.md
[TestingAsserts]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/testing/asserts/asserts.temper.md
[TypesConnected]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/connected/connected.temper.md
[TypesDate]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/date/date.temper.md
[TypesDenseBitVector]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/dense-bit-vector/dense-bit-vector.temper.md
[TypesDeque]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/deque/deque.temper.md
[TypesFloatBasics]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/float/basics/basics.temper.md
[TypesFloatOps]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/float/ops/ops.temper.md
[TypesIntBasics]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/int/basics/basics.temper.md
[TypesIntLimits]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/int/limits/limits.temper.md
[TypesIntShifty]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/int/shifty/shifty.temper.md
[TypesJsonSyntaxTree]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/json-syntax-tree/json-syntax-tree.temper.md
[TypesListEmpty]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/list/empty/empty.temper.md
[TypesListLongLiteral]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/list/long-literal/long-literal.temper.md
[TypesListOperations]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/list/operations/operations.temper.md
[TypesListReduce]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/list/reduce/reduce.temper.md
[TypesListSorting]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/list/sorting/sorting.temper.md
[TypesMap]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/map/map.temper.md
[TypesNetresponse]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/netresponse/netresponse.temper.md
[TypesNetresponseNotFound]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/netresponse-not-found/netresponse-not-found.temper.md
[TypesStringBuild]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/string/build/build.temper.md
[TypesStringIndices]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/string/indices/indices.temper.md
[TypesStringIsEmpty]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/string/is-empty/is-empty.temper.md
[TypesStringRead]: https://github.com/temperlang/temper/blob/main/functional-test-suite/src/commonMain/resources/types/string/read/read.temper.md
