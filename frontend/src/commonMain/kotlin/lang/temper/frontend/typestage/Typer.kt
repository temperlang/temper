package lang.temper.frontend.typestage

import lang.temper.ast.TreeVisit
import lang.temper.builtin.BuiltinFuns
import lang.temper.builtin.GetStaticOp
import lang.temper.builtin.NotNullFn
import lang.temper.builtin.RttiCheckFunction
import lang.temper.builtin.SETP_ARITY
import lang.temper.builtin.Types
import lang.temper.builtin.asReifiedType
import lang.temper.builtin.isDotHelperCall
import lang.temper.builtin.isNotNullCall
import lang.temper.common.AtomicCounter
import lang.temper.common.Either
import lang.temper.common.KBitSet
import lang.temper.common.Log
import lang.temper.common.MultilineOutput
import lang.temper.common.TextTable
import lang.temper.common.abbreviate
import lang.temper.common.asciiUnTitleCase
import lang.temper.common.buildListMultimap
import lang.temper.common.ignore
import lang.temper.common.logIf
import lang.temper.common.putMultiList
import lang.temper.common.putMultiSet
import lang.temper.common.removeMatching
import lang.temper.common.subListToEnd
import lang.temper.env.Environment
import lang.temper.format.logTokens
import lang.temper.format.toStringViaTokenSink
import lang.temper.frontend.Module
import lang.temper.frontend.ModuleNamingContext
import lang.temper.frontend.adjustDeclarationMetadataWithSinglyAssignedHints
import lang.temper.frontend.core.CoreModule
import lang.temper.frontend.syntax.isAssignment
import lang.temper.interp.New
import lang.temper.interp.docgenalts.isPreserveCall
import lang.temper.interp.forEachActual
import lang.temper.log.LogEntry
import lang.temper.log.LogSink
import lang.temper.log.MessageTemplate
import lang.temper.log.Position
import lang.temper.log.Positioned
import lang.temper.name.BuiltinName
import lang.temper.name.CoreCodeLocation
import lang.temper.name.ExportedName
import lang.temper.name.InternalModularName
import lang.temper.name.ModularName
import lang.temper.name.ResolvedName
import lang.temper.name.Symbol
import lang.temper.type.Abstractness
import lang.temper.type.AndType
import lang.temper.type.BubbleType
import lang.temper.type.CallMemberAccessor
import lang.temper.type.DotHelper
import lang.temper.type.DotMember
import lang.temper.type.ExtensionResolution
import lang.temper.type.ExtraNonNormativeParameterInfo
import lang.temper.type.FunctionType
import lang.temper.type.GetMemberAccessor
import lang.temper.type.InternalMemberAccessor
import lang.temper.type.InvalidType
import lang.temper.type.Member
import lang.temper.type.MemberOverride2
import lang.temper.type.MemberShape
import lang.temper.type.MethodKind
import lang.temper.type.MethodShape
import lang.temper.type.MkType
import lang.temper.type.NominalType
import lang.temper.type.OperatorMember
import lang.temper.type.OrType
import lang.temper.type.PropertyShape
import lang.temper.type.SetMemberAccessor
import lang.temper.type.StaticExtensionResolution
import lang.temper.type.StaticPropertyShape
import lang.temper.type.StaticType
import lang.temper.type.SuperTypeTree
import lang.temper.type.TopType
import lang.temper.type.TypeBindingMapper
import lang.temper.type.TypeContext
import lang.temper.type.TypeFormal
import lang.temper.type.TypeShape
import lang.temper.type.Variance
import lang.temper.type.Visibility
import lang.temper.type.VisibleMemberShape
import lang.temper.type.WellKnownTypes
import lang.temper.type.WellKnownTypes.anyValueType
import lang.temper.type.WellKnownTypes.booleanType
import lang.temper.type.WellKnownTypes.booleanType2
import lang.temper.type.WellKnownTypes.functionType
import lang.temper.type.WellKnownTypes.functionType2
import lang.temper.type.WellKnownTypes.invalidType2
import lang.temper.type.WellKnownTypes.typeType2
import lang.temper.type.WellKnownTypes.voidType2
import lang.temper.type.addTypeNamesMentionedTo
import lang.temper.type.excludeBubble
import lang.temper.type.excludeNull
import lang.temper.type.excludeNullAndBubble
import lang.temper.type.isNeverType
import lang.temper.type.isNullType
import lang.temper.type.matches
import lang.temper.type.mentions
import lang.temper.type.mentionsInvalid
import lang.temper.type2.AdHocArrowTypes
import lang.temper.type2.Callee
import lang.temper.type2.CalleePriority
import lang.temper.type2.DefinedNonNullType
import lang.temper.type2.InputBound
import lang.temper.type2.InternalTyperFailureException
import lang.temper.type2.MkType2
import lang.temper.type2.OutputBound
import lang.temper.type2.PositionedType
import lang.temper.type2.Signature2
import lang.temper.type2.SolverVarNamer
import lang.temper.type2.Type2
import lang.temper.type2.TypeContext2
import lang.temper.type2.TypeReason
import lang.temper.type2.TypeVar
import lang.temper.type2.UntypedCall
import lang.temper.type2.at
import lang.temper.type2.hackMapNewStyleToOld
import lang.temper.type2.hackMapOldStyleActualsToNew
import lang.temper.type2.hackMapOldStyleToNew
import lang.temper.type2.hackTryStaticTypeToSig
import lang.temper.type2.inferBounds
import lang.temper.type2.invalidSig
import lang.temper.type2.mapType
import lang.temper.type2.passTypeOf
import lang.temper.type2.withType
import lang.temper.value.BasicTypeInferences
import lang.temper.value.BasicTypeInferencesTree
import lang.temper.value.BlockTree
import lang.temper.value.CallTree
import lang.temper.value.CallTypeInferences
import lang.temper.value.CallTypeInferencesTree
import lang.temper.value.DeclTree
import lang.temper.value.EscTree
import lang.temper.value.FunTree
import lang.temper.value.InterpreterCallback
import lang.temper.value.LeftNameLeaf
import lang.temper.value.MacroValue
import lang.temper.value.NAryFn
import lang.temper.value.NameLeaf
import lang.temper.value.NoTypeInferencesTree
import lang.temper.value.PreserveFn
import lang.temper.value.PseudoCodeDetail
import lang.temper.value.ReifiedType
import lang.temper.value.RightNameLeaf
import lang.temper.value.StayLeaf
import lang.temper.value.TEdge
import lang.temper.value.TFunction
import lang.temper.value.TNull
import lang.temper.value.TString
import lang.temper.value.TSymbol
import lang.temper.value.TType
import lang.temper.value.Tree
import lang.temper.value.TypeInferencesHaver
import lang.temper.value.TypeReasonElement
import lang.temper.value.Value
import lang.temper.value.ValueLeaf
import lang.temper.value.factorySignatureFromConstructorSignature
import lang.temper.value.firstArgumentIndex
import lang.temper.value.fnSymbol
import lang.temper.value.functionContained
import lang.temper.value.functionalInterfaceSymbol
import lang.temper.value.isNewCall
import lang.temper.value.isNullaryNeverCall
import lang.temper.value.isPureVirtualBody
import lang.temper.value.isTypeAngleCall
import lang.temper.value.lookThroughDecorations
import lang.temper.value.nameContained
import lang.temper.value.optionalSymbol
import lang.temper.value.overloadSymbol
import lang.temper.value.reifiedTypeContained
import lang.temper.value.staticExtensionSymbol
import lang.temper.value.superSymbol
import lang.temper.value.symbolContained
import lang.temper.value.toLispy
import lang.temper.value.toPseudoCode
import lang.temper.value.type2ForValue
import lang.temper.value.typeForValue
import lang.temper.value.typeFromSignature
import lang.temper.value.typeSymbol
import lang.temper.value.unpackPairValue
import lang.temper.value.valueContained
import lang.temper.value.void
import kotlin.contracts.ExperimentalContracts
import kotlin.contracts.contract
import kotlin.math.min

private const val DEBUG = false
private const val DEBUG_LATE_TYPE_CHECK = false

/**
 * Fills in [typeInferences][Tree.typeInferences] for each AST node under the root passed to
 * [Typer.type].
 *
 * For variables with declared type, the inferences are straightforward.
 *
 * For temporaries and other symbols the inferences are based on solving constraints between
 * reads and writes.
 *
 * For calls, result types are inferred based on inputs where possible, but otherwise take into
 * account context, so the call to `emptyList()`
 *
 *     let s: List<String> = emptyList();
 *
 * might relate the contextual type `List<String>` to its return type of `List<T>` to infer that
 * the instantiation of `<T>` for this call is `<String>`.
 *
 * For function definitions ([FunTree]s), the result type is a [FunctionType] based on the declared
 * types of inputs, outputs, and formal type parameters.  We assume that input parameters without a
 * type have type `AnyValue`.
 *
 * TODO: This implementation does not currently correctly type values that require contextual
 * information.  TODO: For values like tuples that contain a nested empty list, reverse engineer
 * a constructor call and use that to type the value.
 *
 * Any time it infers an [InvalidType][lang.temper.type.InvalidType] it also logs an error message
 * to [module]'s log sink. TODO: make this true
 */
internal class Typer(
    private val module: Module,
    /** An environment used to type builtins. */
    private val env: Environment,
) {
    // Mask global console so that debug trace doesn't spam for CoreModule
    private val console = module.console

    private val isProcessingCore = module.loc is CoreCodeLocation
    private val typeContext = TypeContext()
    private val typeContext2 = TypeContext2()
    private lateinit var ti: TypingInfo
    private val solverVarNamer = SolverVarNamer.new()

    // For convenience rather than recreating on demand when needed.
    private val reorderArgsHelper = ReorderArgs(root = module.generatedCode!!) {
        ti.decision(it)?.variant2
    }

    private inner class InitializerInfo(
        /** Count down for initializers that still need to be counted. */
        val initializers: List<Tree>,
    ) {
        /** For each initializer, set if the initializer has been typed. */
        val checkedMask = KBitSet(initializers.size)

        /** Set true if we see an initializer that assigns `null` */
        var assignedNullable: Boolean = false

        init {
            for ((i, initializer) in initializers.withIndex()) {
                val assignment = initializer.incoming!!.source as CallTree
                if (ti.isDecided(assignment)) {
                    checkedMask.set(i)
                }
            }
        }

        /** True if we've marked all initializers as initialized. */
        fun allChecked() = checkedMask.nextClearBit(0) >= initializers.size

        override fun toString() =
            "InitializerInfo(typedMask=$checkedMask, assignedNullable=$assignedNullable)"
    }

    private class Decision private constructor(
        // This class allows storing either old or new style type info
        // and retrieving either old or new style type info, as an
        // intermediate step towards dealing with only new style info.
        private val types: Pair<Lazy<StaticType>, Lazy<Type2>>,
        private val variants: Pair<Lazy<FunctionType>, Lazy<Signature2>>?,
        private val bindingMaps: Pair<Lazy<Map<TypeFormal, StaticType>>, Lazy<Map<TypeFormal, Type2>>>?,
        val explanations: List<TypeReasonElement>,
    ) {
        val type: StaticType get() = types.first.value
        val type2: Type2 get() = types.second.value

        val variant: FunctionType? get() = variants?.first?.value
        val variant2: Signature2? get() = variants?.second?.value

        val bindings: Map<TypeFormal, StaticType>? get() = bindingMaps?.first?.value
        val bindings2: Map<TypeFormal, Type2>? get() = bindingMaps?.second?.value

        override fun toString(): String = buildString {
            append("Decision(type=")
            val (t1, t2) = types
            append(if (t1.isInitialized()) { "($t1, " } else { "(???, " })
            append(if (t2.isInitialized()) { "$t2)" } else { "???)" })
            if (variants != null) {
                val (v1, v2) = variants
                append(", variant=")
                append(if (v1.isInitialized()) { "($v1, " } else { "(???, " })
                append(if (v2.isInitialized()) { "$v2)" } else { "???)" })
            }
            if (bindingMaps != null) {
                val (b1, b2) = bindingMaps
                append(", bindings=")
                append(if (b1.isInitialized()) { "($b1, " } else { "(???, " })
                append(if (b2.isInitialized()) { "$b2)" } else { "???)" })
            }
            if (explanations.isNotEmpty()) {
                append(", explanations=$explanations")
            }
            append(")")
        }

        fun copy(type: Type2) = Decision(
            types = Pair(lazy { hackMapNewStyleToOld(type) }, lazyOf(type)),
            variants = variants,
            bindingMaps = bindingMaps,
            explanations = explanations,
        )

        fun copy(explanations: List<TypeReasonElement>) = Decision(
            types = types,
            variants = variants,
            bindingMaps = bindingMaps,
            explanations = explanations,
        )

        constructor(
            type: StaticType,
            variant: FunctionType? = null,
            bindings: Map<TypeFormal, StaticType>? = null,
            explanations: List<TypeReasonElement> = listOf(),
        ) : this(
            types = Pair(lazyOf(type), lazy { hackMapOldStyleToNew(type) }),
            variants = variant?.let { Pair(lazyOf(it), lazy { hackTryStaticTypeToSig(it)!! }) },
            bindingMaps = bindings?.let { Pair(lazyOf(it), lazy { hackMapOldStyleActualsToNew(it) }) },
            explanations = explanations,
        )

        constructor(
            type: Type2,
            variant: Signature2? = null,
            bindings: Map<TypeFormal, Type2>? = null,
            explanations: List<TypeReasonElement> = listOf(),
        ) : this(
            types = Pair(lazy { hackMapNewStyleToOld(type) }, lazyOf(type)),
            variants = variant?.let { Pair(lazy { typeFromSignature(it) }, lazyOf(it)) },
            bindingMaps = bindings?.let {
                Pair(
                    lazy { it.mapValues { (_, v) -> hackMapNewStyleToOld(v) } },
                    lazyOf(it),
                )
            },
            explanations = explanations,
        )
    }

    private inner class TypingInfo(val typerPlan: TyperPlan) {
        private val bindings = mutableMapOf<ResolvedName, StaticType>()
        private val decisions = mutableMapOf<Tree, Decision>()
        val initializerInfo = mutableMapOf<ResolvedName, InitializerInfo>()
        val lateTypedCalls = mutableListOf<LateTypedCall>()
        val callsRequirePostProcessing = mutableListOf<LateTypedCall>() // TODO: delete me?
        private val extensionReceiverTypes: Map<ResolvedName, List<StaticType>>

        private val callTreeToAliasedCall = typerPlan.aliasedCalls.values.associateBy {
            it.aliased
        }

        private val forwardingNames: Map<ResolvedName, List<ResolvedName>>

        init {
            val forwardingNames = mutableMapOf<ResolvedName, MutableList<ResolvedName>>()
            typerPlan.mayInferTypeForVariableFrom.forEach { (toName, fromNames) ->
                check(toName is ResolvedName)
                fromNames.forEach { fromName ->
                    forwardingNames.putMultiList(fromName as ResolvedName, toName)
                }
            }
            this.forwardingNames = forwardingNames.mapValues { it.value.toList() }
            this.extensionReceiverTypes = buildListMultimap {
                for (declTree in typerPlan.declarations.values) {
                    val parts = declTree.parts ?: continue
                    for (e in parts.metadataSymbolMultimap[staticExtensionSymbol] ?: emptyList()) {
                        val (t, _) = unpackPairValue(e.valueContained ?: continue) ?: continue
                        val rt = TType.unpackOrNull(t)
                        if (rt is ReifiedType) {
                            putMultiList(parts.name.content as ResolvedName, rt.type)
                        }
                    }
                }
            }
        }

        fun bind(name: ResolvedName, type: StaticType) {
            console.groupIf(DEBUG, "Binding $name: $type") {
                bindings.compute(name) { _, old ->
                    when (old) {
                        null -> type
                        else -> mergeTypeArgs(from = type, into = old)
                    }
                }
                // If this name directly implies the type of another, record that.
                for (forwardingName in forwardingNames[name] ?: emptyList()) {
                    if (forwardingName !in bindings) {
                        console.logIf(DEBUG) { "$name implies type of $forwardingName" }
                        bind(forwardingName, type)
                    }
                }
                // If name is of a typed member, then store the type with the member.
                val member = typerPlan.namesToLocalMemberShapes[name]
                if (member is VisibleMemberShape) {
                    console.logIf(DEBUG) {
                        "Storing type of $name with ${member.enclosingType.name}.${
                            member.symbol.text
                        } as $type"
                    }
                    when (member) {
                        is PropertyShape -> member.descriptor = hackMapOldStyleToNew(type)
                        is MethodShape -> member.descriptor = hackTryStaticTypeToSig(type)
                        is StaticPropertyShape ->
                            member.descriptor =
                                if (fnSymbol in member.metadata) {
                                    hackTryStaticTypeToSig(type)
                                } else {
                                    hackMapOldStyleToNew(type)
                                }
                    }

                    val initializers = typerPlan.initializers[name]
                    if (member.parameterInfo == null && initializers?.size == 1 && initializers[0] is FunTree) {
                        // Store parameter names with method and function-like static property shapes
                        // so that, when generating adapters and overrides, we have ready access to
                        // name hints.
                        member.parameterInfo = (initializers[0] as? FunTree)?.parts?.let { funParts ->
                            ExtraNonNormativeParameterInfo(funParts)
                        }
                    }
                }
            }
        }

        fun decide(tree: Tree, type: StaticType) = decide(tree, Decision(type))
        fun decide(tree: Tree, decision: Decision) {
            decisions[tree] = decision
        }
        fun clearDecision(tree: Tree) {
            decisions.remove(tree)
        }

        fun isInsufficientlyTyped(name: ResolvedName) = bindings[name]?.hasUnbound() ?: true

        fun isUnbound(name: ResolvedName) = name !in bindings
        fun isDecided(tree: Tree) = tree in decisions
        fun isUndecided(tree: Tree) = !isDecided(tree)

        fun binding(name: ResolvedName) = bindings[name]
        fun decisionType(tree: Tree?) = decisions[tree]?.type
        fun decisionType2(tree: Tree?) = decisions[tree]?.type2
        fun decision(tree: Tree) = decisions[tree]

        fun extensionReceiverTypes(name: ResolvedName) = extensionReceiverTypes[name] ?: emptyList()

        /**
         * The late-typed call corresponding to the given argument edge.
         * Late-typed calls can be aliased via a name or directly nested.
         */
        fun lateTypedCallArgument(argumentEdge: TEdge): LateTypedCall? {
            val argument = argumentEdge.target
            return if (argument is RightNameLeaf) {
                val name = argument.content as ResolvedName
                lateTypedCalls.firstOrNull {
                    it.aliasedCall?.alias == name
                }
            } else {
                lateTypedCalls.firstOrNull {
                    it.callTree.incoming == argumentEdge
                }
            }
        }

        fun sinkTypeOf(name: ResolvedName): StaticType? {
            val nameToReceiver = typerPlan.nameToReceiver
            val visited = mutableSetOf<ResolvedName>()
            val q = ArrayDeque<ResolvedName>()
            q.add(name)
            while (true) {
                val n = q.removeFirstOrNull() ?: break
                if (n in visited) { continue }
                visited.add(n)
                val t = binding(n)
                if (t != null) { return t }
                nameToReceiver[n]?.let {
                    for (next in it) {
                        q.add(next as ResolvedName)
                    }
                }
            }
            return null
        }

        fun aliasedCallFor(call: CallTree): TyperPlan.AliasedCall? = callTreeToAliasedCall[call]

        val bindingsMap: Map<ResolvedName, StaticType> get() = bindings
    }

    fun type(root: BlockTree): Map<ResolvedName, StaticType> {
        if (DEBUG) {
            console.group("Before Typing") {
                root.toPseudoCode(console.textOutput)
            }
        }

        // Make sure any temporaries introduced by the weaver or other micro-passes are marked SSA
        // so the typer can adopt initializer types for unguarded declarations.
        adjustDeclarationMetadataWithSinglyAssignedHints(root)

        val typerPlan = TyperPlan(root, module.outputName)
        // Clean up any type inferences from previous typer runs.
        // This allows us to skip re-typing in typeSubTrees while keeping initializer counts in
        // sync with the count of initializers that have no inferences yet.
        for (tree in typerPlan.typeOrder) {
            if (!tree.isMetadataValue) {
                tree.clearTypeInferences()
            }
        }

        ti = TypingInfo(typerPlan)
        if (DEBUG) {
            console.group("Initializers") {
                typerPlan.initializers.forEach { (k, v) ->
                    console.log("- $k -> ${v.joinToString { abbreviate(it.toPseudoCode()) }}")
                }
            }
        }
        // Pull out declared types
        for ((name) in typerPlan.declarations) {
            val declaredType = typerPlan.declaredType(name)
            if (declaredType != null) {
                val type = if (name in typerPlan.returnNames) {
                    // A return declaration, unlike an input or local declaration,
                    // can be declared as (X throws Bubble).
                    // The local variable to hold the result cannot hold a Bubble because that is
                    // not a real value.
                    excludeBubble(declaredType)
                } else {
                    declaredType
                }
                ti.bind(name as ResolvedName, hackMapNewStyleToOld(type))
            }
        }

        if (DEBUG) {
            console.group("Expressions used in conditions") {
                typerPlan.usedAsCondition.forEach {
                    console.log("- ${abbreviate(it.target.toPseudoCode())}")
                }
            }
        }

        // If a name is used directly in a condition, then its type must be Boolean.
        val namesUsedAsConditions = typerPlan.usedAsCondition.mapNotNull {
            (it.target as? RightNameLeaf)?.content as ResolvedName?
        }.toSet()
        fun maybePreTypeAsBoolean(name: ResolvedName) {
            if (name in namesUsedAsConditions && ti.isUnbound(name) && name is ModularName) {
                console.groupIf(DEBUG, "Pre-typed name used as a condition") {
                    ti.bind(name, booleanType)
                }
            }
        }

        for ((name, initializers) in typerPlan.initializers) {
            check(name is ResolvedName)

            val canPreType = ti.isUnbound(name) && initializers.all {
                // For values and functions, we can often compute a type without context.
                // Functions may be used before their definition, as in co-recursive functions,
                // so typing them and pure function values, early, disentangles problems.
                // We could pre-type functions only if `!shouldDeferFunTreeTyping` but in GenerateCodeStage, we
                // lose previous type information here by skipping, and in TypeStage, lambdas as arguments don't show
                // among initializers, so we don't get them here wrongly.
                it is ValueLeaf || it is FunTree || (it is CallTree && isPreserveCall(it))
            }
            if (canPreType) {
                console.groupIf(DEBUG, "Attempting to pre-type $name") {
                    var allTyped = true
                    var hasInvalid = false
                    val types = mutableListOf<StaticType>()
                    initializers.mapNotNullTo(types) { initializer ->
                        when (initializer) {
                            is ValueLeaf -> preTypeValueLeaf(initializer)
                            is FunTree -> preTypeFunTree(initializer)
                            is CallTree -> typePreserveCall(initializer)
                            else -> error(initializer)
                        }
                        when (val preType = ti.decisionType(initializer)) {
                            null -> {
                                allTyped = false
                                null
                            }
                            InvalidType -> {
                                hasInvalid = true
                                null
                            }
                            else -> preType
                        }
                    }
                    if (allTyped) {
                        if (types.isEmpty() && hasInvalid) {
                            types.add(InvalidType)
                        }
                        console.logIf(DEBUG) { "Pre-typed $name to $types" }
                        ti.bind(name, typeContext.simpleOr(types.toList()))
                    }
                    val member = typerPlan.namesToLocalMemberShapes[name]
                    if (member is MethodShape && initializers.size == 1) {
                        // If it's pure virtual, mark it as such.
                        // We need to not extract pure virtual methods to
                        // functions.
                        val initializer = lookThroughDecorations(
                            initializers.first().incoming!!,
                        ).target
                        if (initializer is FunTree) {
                            val body = initializer.parts?.body
                            if (body.isPureVirtualBody()) {
                                member.isPureVirtual = true
                            }
                        }
                    }
                }
            }

            maybePreTypeAsBoolean(name)

            if (ti.isInsufficientlyTyped(name)) {
                ti.initializerInfo[name] = InitializerInfo(initializers)
            }
        }
        namesUsedAsConditions.forEach { maybePreTypeAsBoolean(it) }

        if (DEBUG) {
            console.group("Initializer Count downs") {
                ti.initializerInfo.forEach { (k, v) ->
                    console.log("- $k -> ${v.initializers.size - v.checkedMask.cardinality()}")
                }
            }
        }

        // Make sure we have types for properties so that we can type property reads.
        console.groupIf(DEBUG, "Make sure properties have types") {
            for ((name, member) in typerPlan.namesToLocalMemberShapes) {
                check(name is ResolvedName)
                val enclosingType = member.enclosingType
                val decl = typerPlan.declarations[name]
                val parts = decl?.parts ?: continue
                if (member is PropertyShape) {
                    if (parts.type == null && ti.isUnbound(name)) {
                        // Try to infer from a (possibly inherited) getter
                        val getter = enclosingType.membersMatching(DotMember(member.symbol)).firstOrNull {
                            it is MethodShape && it.methodKind == MethodKind.Getter && run {
                                val sig = it.descriptor
                                sig != null && sig.typeFormals.isEmpty()
                            }
                        } as MethodShape?
                        val propertyType =
                            getter?.descriptor?.returnType2?.let {
                                hackMapNewStyleToOld(passTypeOf(it))
                            }
                                // TODO(mikesamuel, static-checks): Truly typeless properties are
                                // an anti-pattern.  Maybe forbid them.
                                ?: anyValueType
                        if (getter != null) {
                            console.logIf(DEBUG) {
                                "Assuming type for ${enclosingType.name}.$name from getter ${
                                    getter.enclosingType.name
                                }.${getter.name}: ${getter.descriptor}"
                            }
                        }
                        ti.bind(name, propertyType)
                    }
                }
            }
        }

        // Make sure that we know which members of locally declared types override
        // which members of their super types.
        console.groupIf(DEBUG, "Make sure methods have overrides") {
            for (member in typerPlan.namesToLocalMemberShapes.values) {
                if (member is VisibleMemberShape && member.overriddenMembers == null) {
                    linkOverrides(member, typeContext2, module.logSink)
                    @Suppress("SimplifyBooleanWithConstants")
                    if (DEBUG && !member.overriddenMembers.isNullOrEmpty()) {
                        console.group(
                            "Overridden by ${member.enclosingType.name}.${member.name}: ${member.descriptor}",
                        ) {
                            member.overriddenMembers?.forEach { mo: MemberOverride2 ->
                                console.log(
                                    "- ${mo.superTypeMember.enclosingType.name}.${
                                        mo.superTypeMember.name
                                    }: ${mo.superTypeMemberTypeInSubTypeContext}",
                                )
                            }
                        }
                    }
                }
            }
        }

        for (tree in typerPlan.typeOrder) {
            if (ti.isDecided(tree)) { continue } // Don't redundantly type pre-typed trees
            @Suppress("SimplifyBooleanWithConstants")
            val subTreeDesc = if (DEBUG && !tree.typingIsSpammyInLogs) {
                "${tree.treeType.name} `${abbreviate(tree.toPseudoCode())}`"
            } else {
                null
            }
            @Suppress("SimplifyBooleanWithConstants")
            console.groupIf(
                DEBUG && subTreeDesc != null,
                "Typing $subTreeDesc",
            ) {
                typeSubTree(tree)
                if (DEBUG) {
                    val decision = ti.decision(tree)
                    if (decision != null && subTreeDesc != null) {
                        console.log("-> $decision")
                    }
                }
            }
        }

        // Assume a binding for any names that lack them.  This affects declarations of temporaries
        // that have been found to be not useful, but also affects declarations in user code that
        // are neither read nor initialized.
        for (name in ti.typerPlan.declarations.keys) {
            if (name is InternalModularName && ti.isUnbound(name)) {
                ti.bind(name, TopType)
            }
        }

        if (DEBUG) {
            console.group("Before fill in blanks") {
                console.group("Bindings") {
                    console.logMulti(
                        TextTable(
                            listOf("name", "binding").map { MultilineOutput.of(it) },
                            ti.bindingsMap.map {
                                listOf(
                                    MultilineOutput.of(it.key.toString()),
                                    MultilineOutput.of(it.value.toString()),
                                )
                            },
                        ),
                    )
                }
                console.group("Before fill in blanks") {
                    root.toPseudoCode(console.textOutput, detail = PseudoCodeDetail(true))
                }
            }
        }

        fillInBlanksAndRecheckAssignments(root)

        if (DEBUG) {
            console.group("Before rewrite fail vars of ${root.pos.loc.diagnostic}") {
                root.toPseudoCode(console.textOutput, detail = PseudoCodeDetail(true))
            }
        }

        // Store decisions with nodes
        storeDecisionsInTree(root, skipStored = false)

        // Replace failure branch condition variables with `false` where type info shows it is safe.
        rewriteUsingTypeInformation(root)

        if (DEBUG) {
            console.group("After type check of ${root.pos.loc.diagnostic}") {
                root.toPseudoCode(console.textOutput, detail = PseudoCodeDetail(true))
                console.log(root.toLispy(multiline = true, includeTypeInfo = true))
            }
        }

        return ti.bindingsMap
    }

    private fun storeDecisionsInTree(tree: Tree, skipStored: Boolean) {
        TreeVisit.startingAt(tree)
            .forEachContinuing { t ->
                val decision = ti.decision(t)
                if (decision == null && !(t.needsTypeInfo && t.typeInferences == null && !t.isMetadataValue)) {
                    return@forEachContinuing
                }
                if (skipStored && t.typeInferences != null) {
                    return@forEachContinuing
                }
                when (t) {
                    is NoTypeInferencesTree -> {}
                    is BasicTypeInferencesTree -> if (decision != null) {
                        t.typeInferences = BasicTypeInferences(decision.type2, decision.explanations)
                    } else if (t.needsTypeInfo && !t.isMetadataValue) {
                        val (e, type) = invalid2BecauseMissingType(t, "expr")
                        t.typeInferences = BasicTypeInferences(type, listOf(e))
                    }
                    is CallTypeInferencesTree -> if (decision != null) {
                        t.typeInferences = CallTypeInferences(
                            decision.type2,
                            decision.variant2 ?: invalidSig,
                            decision.bindings2 ?: emptyMap(),
                            decision.explanations,
                        )
                    } else if (t.needsTypeInfo) {
                        val (e, type) = invalid2BecauseMissingType(t, "expr")
                        t.typeInferences = CallTypeInferences(
                            type,
                            invalidSig,
                            emptyMap(),
                            listOf(e),
                        )
                    }
                }
            }
            .visitPreOrder()
    }

    private fun typeSubTree(tree: Tree) {
        when (tree) {
            is BlockTree -> {
                // TODO: After we've eliminated failing branches, we can see whether any bubbles escape is
                // reachable from the start, so know whether the type is (Void throws Bubble) or (Void)
            }
            is CallTree -> typeCallTree(tree)
            is DeclTree -> {
                // Declarations produce `void` which has nothing to do with the type of the
                // declared name.
                ti.decide(tree, WellKnownTypes.voidType)
                // We already pulled the type info out for the name, so no need to update bindings.
            }
            is EscTree -> Unit
            is FunTree -> if (ti.isUndecided(tree)) { // May have been pre-typed
                preTypeFunTree(tree)
            }
            is StayLeaf -> Unit
            is LeftNameLeaf -> Unit // Fill in declarations and assignment lefts later.
            is RightNameLeaf -> {
                val name = tree.content as ResolvedName
                var typeBinding = ti.binding(name)
                if (typeBinding == null) {
                    // We might have typed some initializers but not others.
                    // We should assume at least a partial type because a name may be read after
                    // we reach initializers that can precede it but after initializers that are
                    // on other branches.
                    // This makes us sensitive to the order parallel branches are visited in which
                    // is sub-ideal.
                    val initializers = ti.typerPlan.initializers[name]
                        ?.mapNotNull { ti.decisionType(it) }
                    if (!initializers.isNullOrEmpty()) {
                        typeBinding = typeContext.simpleOr(initializers)
                    }
                }
                if (typeBinding != null) {
                    ti.decide(tree, typeBinding)
                } else if (name !is InternalModularName) {
                    preTypeNonLocalNames(tree)
                } else {
                    // This is probably a use-before-initialization problem.
                    // Fill in later, possibly with InvalidType.
                }
            }
            is ValueLeaf -> if (ti.isUndecided(tree)) { // May have been pre-typed
                var type = typeForValue(tree.content)
                if (type == null) {
                    // If we have a value, like `null`, which does not have a unique type, and
                    // it's directly in a block, we'll never get context, so just pick a nullable
                    // type for it.
                    if (isNullValueLeaf(tree) && tree.incoming?.source is BlockTree) {
                        type = MkType.nullable(WellKnownTypes.emptyType)
                    }
                }
                if (type != null) {
                    ti.decide(tree, type)
                }
            }
        }
    }

    private fun typeCallTree(tree: CallTree) {
        if (isAssignment(tree)) {
            typeAssignmentCall(tree)
        } else if (isNotNullCall(tree)) {
            typeNotNullCall(tree)
        } else if (isTypeAngleCall(tree)) {
            typeTypeAngleCall(tree)
        } else if (isPreserveCall(tree)) {
            typePreserveCall(tree)
        } else {
            typeRegularCall(tree)
        }
    }

    private fun typeRegularCall(tree: CallTree) {
        val typedVariants = fixupCalleeType(tree)

        val priorProblems = mutableListOf<TypeReasonElement>()
        val isNewCall = isNewCall(tree)
        var effectiveCallee = if (isNewCall) {
            tree.child(1)
        } else {
            tree.childOrNull(0)
        }

        var inputTrees = tree.children.subListToEnd(tree.firstArgumentIndex)

        // Does the context in which the call happens place bounds on the return type?
        // For example, if t is the right hand of the assignment, then we might be able to
        // get information about the left-hand side.
        val contextType by lazy { findContext(tree) }

        val explicitActualTypesAndPositions: List<Pair<StaticType, Position>>? =
            if (effectiveCallee is CallTree && isTypeAngleCall(effectiveCallee)) {
                // If the callee is a function to which `<>` is applied, then pull the effective
                // callee out and store the type actuals.
                val typeActuals = effectiveCallee.children.subListToEnd(2)
                effectiveCallee = effectiveCallee.child(1)
                typeActuals.map { explicitActual ->
                    val type = explicitActual.reifiedTypeContained?.type ?: InvalidType
                    type to explicitActual.pos
                }
            } else if (isNewCall && effectiveCallee != null) {
                // Extract explicit type actuals from a reifiedType that has them.
                val reifiedType = effectiveCallee.reifiedTypeContained
                val nominalType = reifiedType?.type as? NominalType
                val probablyHasExplicitTypeActuals = nominalType != null &&
                    nominalType.bindings.size == nominalType.definition.formals.size &&
                    reifiedType.hasExplicitActuals
                if (probablyHasExplicitTypeActuals) {
                    val calleeRight = effectiveCallee.pos.rightEdge
                    nominalType.bindings.map { it to calleeRight }
                } else {
                    null
                }
            } else {
                null
            }

        val effectiveCalleeType = effectiveCallee?.let { ti.decisionType(it) }
        val calleeFn = effectiveCallee?.functionContained
            ?: fnByName(effectiveCallee, env)
        val calleeFnSigs = calleeFn?.sigs

        fun specialize(sig: Signature2): Signature2 {
            val explicitActualTypesAndPositions = explicitActualTypesAndPositions
            return if (explicitActualTypesAndPositions == null) {
                sig
            } else {
                val bindings = buildMap {
                    for (i in sig.typeFormals.indices) {
                        val tf = sig.typeFormals[i]
                        val (actual) = explicitActualTypesAndPositions.getOrNull(i) ?: break
                        this[tf] = hackMapOldStyleToNew(actual)
                    }
                }
                sig.copy(typeFormals = sig.typeFormals.drop(bindings.size)).mapType(bindings)
            }
        }

        val calleeVariants: List<Callee> = buildSet {
            if (isNewCall) {
                val constructorSigs = when (effectiveCalleeType) {
                    null -> {
                        // Late-typed constructor reference
                        return@typeRegularCall
                    }

                    WellKnownTypes.typeType -> {
                        @Suppress("SENSELESS_COMPARISON")
                        check(effectiveCallee != null) // because the type is not null above
                        val variants =
                            constructorVariantsForTypeReference(effectiveCallee)
                        val (type, explanations) =
                            typeForConstructorVariants(effectiveCallee.pos, variants)
                        priorProblems.addAll(explanations)

                        type
                    }

                    else -> listOf()
                }
                constructorSigs.mapNotNullTo(this) { constructorSig ->
                    factorySignatureFromConstructorSignature(constructorSig)?.let {
                        Callee(it, CalleePriority.Default)
                    }
                }
            } else if (typedVariants is SigVariants) {
                typedVariants.sigs.mapTo(this) {
                    Callee(it, CalleePriority.Default)
                }
            } else if (typedVariants != null) {
                for (fnType in typedVariants.fnTypes) {
                    hackTryStaticTypeToSig(fnType)?.let { sig ->
                        add(Callee(sig, CalleePriority.Default))
                    }
                }
            } else if (calleeFnSigs != null && calleeFnSigs.any { it is Signature2 }) {
                calleeFnSigs.mapNotNullTo(this) { anySig ->
                    (anySig as? Signature2)?.let { Callee(it, CalleePriority.Default) }
                }
            } else if (effectiveCalleeType != null) {
                if (effectiveCalleeType is InvalidType) {
                    // Already reported as a problem elsewhere
                } else {
                    var calleeProblem: LogEntry? = null
                    var adjustedCalleeType: StaticType? = null
                    val effectiveCalleeTypeNonNull = excludeNull(effectiveCalleeType)
                    when {
                        isCallable(effectiveCalleeType) -> adjustedCalleeType = effectiveCalleeType
                        isCallable(effectiveCalleeTypeNonNull) -> {
                            adjustedCalleeType = effectiveCalleeTypeNonNull
                            calleeProblem = LogEntry(
                                Log.Error,
                                MessageTemplate.ExpectedSubType,
                                effectiveCallee.pos,
                                listOf(effectiveCalleeTypeNonNull, effectiveCalleeType),
                            )
                        }
                        else -> calleeProblem = LogEntry(
                            Log.Error,
                            MessageTemplate.ExpectedFunctionType,
                            effectiveCallee.pos,
                            listOf(effectiveCalleeType),
                        )
                    }
                    if (calleeProblem != null) {
                        priorProblems.add(TypeReason(calleeProblem))
                    }
                    if (adjustedCalleeType != null) {
                        explodeCalleeType(adjustedCalleeType, CalleePriority.Default, ::specialize)
                    }
                }
            }
        }.toList()

        calleeVariants.firstOrNull()?.let { callee ->
            val reordered =
                reorderArgsHelper.buildPositionalArgs(tree, callee.sig)
            if (reordered != null) {
                inputTrees = reordered
            }
        }

        typeCallByParts2(
            priorProblems = priorProblems,
            calleeVariants = calleeVariants,
            callTree = tree,
            isRttiCall = calleeFn is RttiCheckFunction,
            isNewCall = isNewCall,
            typeActualsAndPositions = explicitActualTypesAndPositions,
            inputTrees = inputTrees,
            contextType = contextType,
        )
    }

    /**
     * Any context in which the call happens that bounds the return type.
     *
     * For example, if `tree` is the right hand of the assignment, then we might be able to
     * use information about the left-hand side to narrow the right-hand side.
     *
     *    let x: List<C> = makeAnEmptyList();
     *
     * The type parameter *C* might be useful in finding narrow bounds for any type
     * parameters that *makeAnEmptyList* has.
     */
    private fun findContext(tree: CallTree): Type2? {
        var incoming = tree.incoming
        while (true) {
            val ancestor = incoming?.source

            if (ancestor is CallTree) {
                if (isAssignment(ancestor) && incoming == ancestor.edge(2)) {
                    // incoming is the right-hand side.
                    val left = ancestor.child(1)
                    if (left is LeftNameLeaf) {
                        val leftName = left.content as ResolvedName
                        val declaredType = ti.typerPlan.declaredType(leftName)
                        if (declaredType != null) {
                            // TODO: once deductions are stored as new-style types,
                            // we can just use the deduction path below.
                            return excludeBubble(declaredType)
                        }

                        val deduction = ti.binding(leftName)
                        if (deduction != null) {
                            // If we know about that name, great.
                            return hackMapOldStyleToNew(deduction)
                        }
                    }
                    // Keep looking upwards.  Assignments can nest.
                    incoming = ancestor.incoming ?: break
                    continue
                }

                // A regular call.  If we have already solved its signature, use the
                // argument type as a context type.
                val decision = ti.decision(ancestor)
                val variant = decision?.variant
                val sig = variant?.let { hackTryStaticTypeToSig(it) }
                if (sig != null) { // TODO: !mentionsInvalid
                    val edgeIndex = ancestor.edges.indexOf(incoming)
                    val argIndex = edgeIndex - ancestor.firstArgumentIndex
                    if (argIndex >= 0) { // is an argument, not the callee
                        val formal = sig.valueFormalForActual(argIndex)?.type
                        if (formal != null) {
                            return formal.mapType(
                                decision.bindings?.mapValues { (_, a) -> hackMapOldStyleToNew(a) }
                                    ?: mapOf(),
                            )
                        }
                    } // TODO: else use the variant as a context type for the callee
                }
            } else if (ancestor is BlockTree) {
                // If the parent is a block with a complex flow, and the expression is
                // used in a branch condition, the context type is Boolean.
                if (incoming in ti.typerPlan.usedAsCondition) {
                    return booleanType2
                }
                if (isNullaryNeverCall(tree)) {
                    // Bubble and panic calls can appear top level to cause an
                    // immediate jump out of the containing function or module body.
                    val blockParent = ancestor.incoming?.source
                    if (blockParent == null) { // Module root
                        val moduleResultName = module.outputName
                        if (moduleResultName != null) {
                            val moduleResultType = ti.binding(moduleResultName)
                            if (moduleResultType != null) {
                                return hackMapOldStyleToNew(excludeBubble(moduleResultType))
                            }
                        } else {
                            return voidType2
                        }
                    } else if (blockParent is FunTree) {
                        val returnType =
                            blockParent.parts?.returnDecl?.parts?.metadataSymbolMap[typeSymbol]
                                ?.reifiedTypeContained
                        if (returnType != null) {
                            var returnTypeUnwrapped = returnType.type2
                            if (returnTypeUnwrapped.definition == WellKnownTypes.resultTypeDefinition) {
                                returnTypeUnwrapped =
                                    returnTypeUnwrapped.bindings.getOrNull(0) ?: invalidType2
                            }
                            return returnTypeUnwrapped
                        }
                        // We should really try to tie this to the inferred return type.
                        return voidType2
                    }
                }
            }
            break
        }
        return null
    }

    private fun typeCallByParts2(
        priorProblems: List<TypeReasonElement>,
        calleeVariants: List<Callee>,
        callTree: CallTree,
        isRttiCall: Boolean,
        isNewCall: Boolean,
        /** If we're calling like `f<Foo, Bar>` this is the `Foo` and `Bar` with position metadata */
        typeActualsAndPositions: List<Pair<StaticType, Position>>?,
        inputTrees: List<Tree>,
        contextType: Type2?,
    ) {
        val pos = callTree.pos

        // Get last second types for functions that are actual arguments.
        typeFunTreesInContext(
            inputTrees,
            calleeVariants,
            typeActualsAndPositions?.map { hackMapOldStyleToNew(it.first) },
        )

        var effectiveTypeActualsAndPositions = typeActualsAndPositions
        val lateTypedParameterIndices = mutableSetOf<Int>()
        // Some bounds require type solving, so skip the fast track.
        var boundsRequireFeedback = false
        val inputBounds: List<InputBound> = buildList {
            // For each input, we have position metadata which comes in handy when generating
            // diagnostics.
            // We also either know the inferred type or the result inference variable for the
            // late-typed call that supplies whose result is the input.
            // If the bound is a value that we cannot pre-type, for example, an empty list or `null`,
            // we need to know which so that we can hand it off to the solver and then, after solving,
            // give it a clear, computed type.
            inputTrees.forEachActual { childIndex, _, _, childI ->
                val lateTypedArgument: LateTypedCall? = ti.lateTypedCallArgument(childI.incoming!!)
                if (lateTypedArgument != null) {
                    lateTypedParameterIndices.add(childIndex)
                }
                var inferredType = ti.decisionType(childI)
                if (inferredType != null && (inferredType.isNullType || inferredType.isNeverType)) {
                    inferredType = null
                }
                add(
                    when {
                        lateTypedArgument != null -> InputBound.UntypedCallInput(
                            childI.pos,
                            lateTypedArgument.passVar,
                        )

                        isRttiCall && childIndex == 1 && childI is ValueLeaf && childI.content.typeTag == TType -> {
                            // If we have a complete target type, express it as a type actual.
                            // That way we make better intertwining decisions.
                            // Otherwise, we need an incomplete reification so that context and input types can
                            // be used to compute the missing bindings.
                            val reifiedType = TType.unpack(childI.content)
                            val targetType = reifiedType.type2
                            if (targetType.bindings.size >= targetType.definition.formals.size) { // Complete
                                val inputPos = childI.pos
                                if (effectiveTypeActualsAndPositions == null) {
                                    effectiveTypeActualsAndPositions = listOf(
                                        hackMapNewStyleToOld(targetType) to inputPos,
                                    )
                                }
                                InputBound.Pretyped(
                                    MkType2(WellKnownTypes.typeTypeDefinition).position(inputPos).get()
                                        as PositionedType,
                                )
                            } else {
                                boundsRequireFeedback = true
                                InputBound.IncompleteReification(
                                    pos = childI.pos,
                                    reifiedType = reifiedType,
                                    typeArgumentIndex = 0,
                                    typeVar = solverVarNamer.unusedTypeVar("checkedType"),
                                    reificationEdge = childI.incoming,
                                    describedValueArgumentIndex = 0,
                                )
                            }
                        }

                        inferredType is AndType && inferredType.members.all { it is FunctionType } ->
                            InputBound.Pretyped(hackMapOldStyleToNew(functionType, childI.pos) as PositionedType)

                        inferredType != null -> InputBound.Pretyped(
                            hackMapOldStyleToNew(inferredType, childI.pos) as PositionedType,
                        )

                        childI is ValueLeaf ->
                            InputBound.ValueInput(
                                childI,
                                solverVarNamer.unusedTypeVar(
                                    childI.content.typeTag.name.displayName.asciiUnTitleCase(),
                                ),
                            )

                        childI is FunTree && childI.parts != null -> {
                            val parts = childI.parts!!
                            InputBound.LambdaBound(
                                childI.pos,
                                parts.formals.map {
                                    it.parts?.type?.reifiedTypeContained?.type2
                                },
                                parts.returnDecl?.let {
                                    it.parts?.type?.reifiedTypeContained?.type2
                                },
                            )
                        }

                        else -> InputBound.Typeless(childI.pos)
                    },
                )
            }
        }
        val hasTrailingBlock = inputTrees.lastOrNull() is FunTree

        val outputBounds = buildList<OutputBound> outputBounds@{
            if (isNewCall) {
                val typeEdge = callTree.edge(1)
                val typeTree = typeEdge.target
                val reifiedType = typeTree.reifiedTypeContained
                    ?: return@outputBounds
                val constructedType = reifiedType.type2
                val typeFormals = constructedType.definition.formals
                val typeActuals = constructedType.bindings
                if (typeFormals.size > typeActuals.size) {
                    // A partial type
                    boundsRequireFeedback = true
                    add(
                        InputBound.IncompleteReification(
                            pos = typeTree.pos,
                            reifiedType = reifiedType,
                            typeArgumentIndex = -1,
                            typeVar = solverVarNamer.unusedTypeVar("constructedType"),
                            reificationEdge = typeEdge,
                            describedValueArgumentIndex = null,
                        ),
                    )
                } else if (typeFormals.isNotEmpty() && typeFormals.size == typeActuals.size) {
                    add(InputBound.Pretyped(constructedType.at(typeTree.pos)))
                }
            }
        }
        if (!boundsRequireFeedback && isNewCall) {
            val typeConstructed = callTree.childOrNull(1)?.reifiedTypeContained?.type2
            if (typeConstructed != null && typeConstructed.bindings.size < typeConstructed.definition.formals.size) {
                // An incomplete type that needs completion, like `new Pair(k, v)` instead of `new Pair<K, V>(k, v)`.
                boundsRequireFeedback = true
            }
        }

        val aliasedCall = ti.aliasedCallFor(callTree)?.let {
            if (it.use.isDirectlyNestedCallParameter) {
                // Aliased call is used as a call parameter
                it
            } else {
                null
            }
        }
        val nestingCall =
            if (aliasedCall == null && callTree.isDirectlyNestedCallParameter) {
                callTree.incoming
            } else {
                null
            }
        val intertwining = checkNeedToLateTypeCall(
            nestingCall = nestingCall,
            aliasedCall = aliasedCall,
            calleeVariants = calleeVariants,
            contextType = contextType,
            explicitActualTypesAndPositions = effectiveTypeActualsAndPositions,
            lateTypedParameterIndices = lateTypedParameterIndices,
            argumentsSupplied = inputTrees.indices,
        )
        if (intertwining == LateType2CheckResult.TypeLater) {
            // Schedule for late typing per intertwined call comment at top of typeBlock()
            queueCallForLateTyping(
                aliasedCall = aliasedCall,
                nestingCall = nestingCall,
                inputTrees = inputTrees,
                inputBounds = inputBounds,
                outputBounds = outputBounds,
                hasTrailingBlock = hasTrailingBlock,
                contextType = contextType,
                passVar = solverVarNamer.unusedTypeVar("pass"),
                calleeVariants = calleeVariants,
                explicitActualTypesAndPositions = effectiveTypeActualsAndPositions,
            )
            return
        }

        val problems = priorProblems.toMutableList()
        // Call does not need to be typed late.
        // See if there are late-typed calls we can type along with this one.
        // If we need to intertwine this with a call C, because C's result is assigned to a t#123
        // that is an input to this call, then there may be a late-typed call D that is assigned to
        // one of C's inputs.
        val intertwined = mutableListOf<LateTypedCall>()
        run {
            val q = ArrayDeque<List<Tree>>()
            q.add(inputTrees)
            while (true) {
                val callInputTrees: List<Tree> = q.removeFirstOrNull() ?: break
                val inputNames = callInputTrees.mapNotNull { (it as? RightNameLeaf)?.content }
                val inputEdges = callInputTrees.mapNotNullTo(mutableSetOf()) { it.incoming }
                val lateTypedCalls = ti.lateTypedCalls.removeMatching {
                    it.nestingCall in inputEdges || it.aliasedCall?.alias in inputNames
                }
                for (call in lateTypedCalls) {
                    intertwined.add(call)
                    q.add(call.inputTrees)
                }
                ti.callsRequirePostProcessing.addAll(lateTypedCalls)
            }
        }
        if (
            intertwined.isEmpty() && calleeVariants.size == 1 &&
            calleeVariants.first().sig.typeFormals.isEmpty() &&
            !boundsRequireFeedback
        ) {
            // Fast path for simple functions that do not require TypeSolving.
            val variant = calleeVariants.first()
            ti.decide(
                callTree,
                Decision(
                    type = excludeBubble(variant.sig.returnType2),
                    variant = variant.sig,
                    explanations = problems.toList(),
                ),
            )
            // We would use TypeSolutions for ValueBounds in the slow path to
            // type ambiguous constants, so we still need to specialize some
            // untypable constant inputs.  This handles `null`, but might extend
            // to `listify(null)`, for example.
            val sig = variant.sig
            fixupCalleeTypePost(callTree, sig)
            for ((i, inputTree) in inputTrees.withIndex()) {
                if (inputTree is ValueLeaf && ti.isUndecided(inputTree)) {
                    val formal = sig.valueFormalForActual(i)
                    ti.decide(
                        inputTree,
                        if (formal != null) {
                            Decision(formal.type)
                        } else {
                            Decision(invalidType2, explanations = listOf(becauseRedundantArgument(inputTree)))
                        },
                    )
                }
            }
        } else {
            // We need to create a TypeSolver to infer type variables for one or more calls.
            val calls = mutableListOf(
                UntypedCall(
                    callPosition = pos,
                    calleeVariants = calleeVariants,
                    explicitActuals = effectiveTypeActualsAndPositions,
                    inputBounds = inputBounds,
                    outputBounds = outputBounds,
                    hasTrailingBlock = hasTrailingBlock,
                    contextType = contextType,
                    passVar = null,
                    destination = callTree,
                    inputTrees = inputTrees,
                ),
            )
            intertwined.mapTo(calls) {
                UntypedCall(
                    callPosition = it.callTree.pos,
                    calleeVariants = it.calleeVariants,
                    explicitActuals = it.explicitActualTypesAndPositions,
                    inputBounds = it.inputBounds,
                    outputBounds = it.outputBounds,
                    hasTrailingBlock = it.hasTrailingBlock,
                    contextType = it.contextType,
                    passVar = it.passVar,
                    destination = it.callTree,
                    inputTrees = it.inputTrees,
                )
            }

            var internalError: InternalTyperFailureException? = null
            try {
                inferBounds(typeContext, typeContext2, solverVarNamer, calls, debug = DEBUG)
            } catch (e: InternalTyperFailureException) {
                internalError = e
            }

            if (internalError != null) {
                val first = calls.first().callPosition
                val rest = calls.subList(1, calls.size).map { it.callPosition }
                val problem = LogEntry(
                    Log.Error,
                    MessageTemplate.InternalErrorTyper,
                    first,
                    listOf(internalError.constraintDump, rest),
                )
                for (call in calls) {
                    val callSite = call.destination
                    val allExplanations = buildList {
                        call.explanations?.let { addAll(it) }
                        add(TypeReason(problem))
                    }
                    val decision = Decision(
                        type = call.passType ?: invalidType2,
                        variant = invalidSig,
                        bindings = call.bindings ?: emptyMap(),
                        explanations = allExplanations,
                    )
                    ti.decide(callSite, decision)
                }
                return
            }

            for (call in calls) {
                val callSite = call.destination
                var explanations = call.explanations ?: emptyList()
                if (callSite === callTree) { // Not an inter-twined call
                    explanations = explanations + problems
                }
                val chosenCallee = call.chosenCallee?.let { i -> call.calleeVariants[i] }
                val variant = chosenCallee?.sig
                val decision = Decision(
                    type = call.passType ?: invalidType2,
                    variant = variant,
                    bindings = call.bindings ?: emptyMap(),
                    explanations = explanations,
                )
                ti.decide(callSite, decision)
                fixupCalleeTypePost(callSite, chosenCallee?.sig)
                // Now that we have an exact variant and bindings, type any remaining function trees.

                if (chosenCallee != null && call.inputTrees.any { it is FunTree && ti.isUndecided(it) }) {
                    val bindings2 = (call.bindings ?: emptyMap())
                    val sigInContext = chosenCallee.sig.mapType(bindings2)
                    for ((index, inputTree) in call.inputTrees.withIndex()) {
                        if (inputTree is FunTree && ti.isUndecided(inputTree)) {
                            val formal = sigInContext.valueFormalForActual(index)?.type
                            val wantedSig = formal?.let {
                                withType(it, fn = { _, sig, _ -> sig }, fallback = { null })
                            }
                            preTypeFunTree(inputTree, wantedSig)
                        }
                    }
                }

                // Store solved types with ambiguous value bounds
                for (inputBound in call.inputBounds) {
                    if (inputBound is InputBound.ValueInput) {
                        val valueLeaf = inputBound.valueLeaf
                        if (ti.isUndecided(valueLeaf)) {
                            val solution = inputBound.valueSolvedType
                            if (solution != null) {
                                ti.decide(valueLeaf, hackMapNewStyleToOld(solution))
                            }
                        }
                    }
                }

                // Store the actual variant chosen with the callee now that we know it.
                if (!isNewCall(callSite)) {
                    val variantType = AdHocArrowTypes.definedTypeForSig(decision.variant2 ?: invalidSig)
                    val callee = callSite.child(0)
                    val storedCalleeType = ti.decisionType2(callee)
                    if (variantType != storedCalleeType) {
                        if (!variantType.mentionsInvalid) {
                            when (callee as TypeInferencesHaver) {
                                is BasicTypeInferencesTree -> ti.decide(
                                    callee,
                                    ti.decision(callee)?.copy(type = variantType)
                                        ?: Decision(variantType),
                                )

                                is CallTypeInferencesTree ->
                                    ti.decision(callee)?.let { decision ->
                                        ti.decide(callee, decision.copy(type = variantType))
                                    }

                                is NoTypeInferencesTree -> Unit
                            }
                        }
                    }
                }

                // If we have a delayed nullary-never call or a context-typed `[]` (see TyperPlan),
                // we should go ahead and roll it back to complete the typing of any assignment
                // it's part of.
                if (isNullaryNeverCall(callSite) || callSite in ti.typerPlan.contextTypedInitializers) {
                    val parent = callSite.incoming?.source
                    if (parent is CallTree && isAssignment(parent) && ti.isUndecided(parent)) {
                        typeAssignmentCall(parent)
                    }
                }
            }
        }

        // We do nothing for `=` calls that wrap late-typed calls.
        // Revisit their parents to type those.
        console.groupIf(DEBUG, "Revisiting late-typed calls") {
            for (lateTypedCall in intertwined) {
                var ancestor = lateTypedCall.callTree.incoming?.source
                while (ancestor is CallTree && ti.isUndecided(ancestor)) {
                    typeCallTree(ancestor)
                    ancestor = ancestor.incoming?.source
                }
            }
        }
    }

    private fun postTypeDeclTree(tree: DeclTree) {
        val parts = tree.parts ?: return
        val type = ti.binding(parts.name.content as ResolvedName)
        if (type != null) {
            // Optional expressions may be value references that need context to type.
            // For example, a `null` default expression like
            //     let f(x: Int? = null) { ... }
            val optionalEdges = parts.metadataSymbolMultimap[optionalSymbol] ?: listOf()
            for (optionalEdge in optionalEdges) {
                val optionalTree = optionalEdge.target
                if (optionalTree is ValueLeaf && ti.isUndecided(optionalTree)) {
                    preTypeValueLeaf(optionalTree)
                    if (ti.isUndecided(optionalTree)) {
                        ti.decide(optionalTree, Decision(type))
                    }
                }
            }
        }
    }

    private fun typeFunTreesInContext(args: List<Tree>, variants: List<Callee>, typeActuals: List<Type2>?) {
        args.forEachActual { _, argIndex, _, argTree ->
            if (argTree is FunTree && ti.isUndecided(argTree)) {
                // See if we can use callee information for better fun type inference.
                // We can only do this if the argument does not depend on any unknown type
                // parameter, because that would lead to typing a function
                // with a type parameter out its scope.
                val wantedSig: Signature2? = typeContext2.valueFormalTypeAt(variants, argIndex, typeActuals)?.let {
                    withType(it, fn = { _, sig, _ -> sig }, fallback = { null })
                }
                if (wantedSig != null) {
                    preTypeFunTree(argTree, wantedSig = wantedSig)
                }
            }
        }
    }

    private fun queueCallForLateTyping(
        aliasedCall: TyperPlan.AliasedCall?,
        nestingCall: TEdge?,
        inputTrees: List<Tree>,
        inputBounds: List<InputBound>,
        outputBounds: List<OutputBound>,
        hasTrailingBlock: Boolean,
        contextType: Type2?,
        passVar: TypeVar,
        calleeVariants: List<Callee>,
        explicitActualTypesAndPositions: List<Pair<StaticType, Position>>?,
    ) {
        ti.lateTypedCalls.add(
            LateTypedCall(
                aliasedCall = aliasedCall,
                nestingCall = nestingCall,
                inputTrees = inputTrees,
                inputBounds = inputBounds,
                outputBounds = outputBounds,
                hasTrailingBlock = hasTrailingBlock,
                contextType = contextType,
                passVar = passVar,
                calleeVariants = calleeVariants,
                explicitActualTypesAndPositions = explicitActualTypesAndPositions,
            ),
        )
    }

    /**
     * Per the intertwined call comment in [TyperPlan], checks whether a call should be typed late.
     *
     * @return null if not eligible.  If eligible, a pair with the variants which require
     *     intertwining, and those that don't.
     */
    private fun checkNeedToLateTypeCall(
        nestingCall: TEdge?,
        aliasedCall: TyperPlan.AliasedCall?,
        calleeVariants: List<Callee>,
        contextType: Type2?,
        explicitActualTypesAndPositions: List<Pair<StaticType, Position>>?,
        lateTypedParameterIndices: Set<Int>,
        argumentsSupplied: IntRange, // TODO: Set<Int> when we get to named arguments
    ): LateType2CheckResult {
        // A call is eligible for combining when
        // 1. We have something to combine it with
        // 2. We do not have explicit type actuals
        // 3. callee has a function type variant F, that has a type formal, <T>, such that
        //    a. <T> is not mentioned in F's return type OR there is no context type, AND
        //    b. there does not exist an input type in F that
        //       i. mentions <T> AND
        //       ii. corresponds to a supplied input, AND
        //       iii. that input is not itself a late typed call, i.e., inter-twined with this call
        // We do some of these checks out of order so that we can distinguish between the cases
        // where we do not need to inter-twine because we have enough information from inputs (3.b)
        // and we only have enough information because of the context type (3.a).

        // Per 2, check whether supplied actuals are complete
        if (
            explicitActualTypesAndPositions?.all {
                @Suppress("USELESS_IS_CHECK") // We may allow wildcards shortly
                it.first is StaticType
            } == true
        ) {
            return LateType2CheckResult.Immediate
        }

        console.groupIf(DEBUG_LATE_TYPE_CHECK, "checkingNeedToLateTypeCall") {
            console.logIf(DEBUG_LATE_TYPE_CHECK) {
                "calleeVariants=$calleeVariants, late=$lateTypedParameterIndices,${
                    ""
                } supplied=$argumentsSupplied, contextType=$contextType"
            }

            // Find the function type variants: the Fs above.
            if (calleeVariants.isEmpty()) {
                // Don't know how to inter-twine untyped callees
                return@checkNeedToLateTypeCall LateType2CheckResult.Immediate
            }

            // Gather info for 3.a checks and to distinguish later between
            // SelfSufficient and NeedsContextType
            val hasContextType = contextType != null
            var contextUseful = false // Until shown otherwise

            // Per 3.b, check whether one or more variant callee types has one or more type
            // parameters that do not appear in the type of any supplied & already typed argument.
            var allCoveredBySpecifiedInputs = true
            var allCoveredBySpecifiedInputsOrContext = true
            for (variant in calleeVariants) {
                if (variant.sig.typeFormals.isEmpty()) {
                    continue // variant is not generic
                }
                val typesMentionedInSuppliedInputs = mutableSetOf<ResolvedName>()
                val sig = variant.sig
                for (argIndex in argumentsSupplied) { // 3.b.ii
                    if (argIndex !in lateTypedParameterIndices) { // 3.b.iii
                        val inputType = sig.valueFormalForActual(argIndex)?.type
                        if (inputType != null) {
                            addTypeNamesMentionedTo(inputType, typesMentionedInSuppliedInputs)
                        }
                    }
                }
                val typesMentionedInReturnType = mutableSetOf<ResolvedName>()
                if (hasContextType) {
                    addTypeNamesMentionedTo(variant.sig.returnType2, typesMentionedInReturnType)
                }
                val typeFormalNames = mutableSetOf<ResolvedName>()
                variant.sig.typeFormals.mapTo(typeFormalNames) { it.name }
                for (typeFormal in variant.sig.typeFormals) {
                    val typeFormalName = typeFormal.name
                    if (typeFormalName !in typesMentionedInSuppliedInputs) { // 3.a
                        @Suppress("SimplifyBooleanWithConstants")
                        console.logIf(DEBUG_LATE_TYPE_CHECK && allCoveredBySpecifiedInputs) {
                            val mentioned = typesMentionedInSuppliedInputs.toMutableSet()
                            mentioned.retainAll(typeFormalNames)
                            "$typeFormalName not covered by input in variant $variant${
                                ""
                            }; !in $mentioned"
                        }
                        allCoveredBySpecifiedInputs = false
                        if (typeFormalName !in typesMentionedInReturnType) { // 3.b
                            @Suppress("SimplifyBooleanWithConstants")
                            console.logIf(
                                DEBUG_LATE_TYPE_CHECK && allCoveredBySpecifiedInputsOrContext,
                            ) {
                                "$typeFormalName not covered by input${
                                    ""
                                } nor context in variant $variant"
                            }
                            allCoveredBySpecifiedInputsOrContext = false
                        } else {
                            contextUseful = true
                        }
                    }
                }
            }

            val lateType2CheckResult = when {
                allCoveredBySpecifiedInputs -> LateType2CheckResult.Immediate
                allCoveredBySpecifiedInputsOrContext -> LateType2CheckResult.UseContextType
                // Check 1: We have something to combine it with
                aliasedCall != null || nestingCall != null -> LateType2CheckResult.TypeLater
                contextUseful -> LateType2CheckResult.UseContextType
                // Constraint solver will fall back to worst-case bounds.
                else -> LateType2CheckResult.Immediate
            }

            console.logIf(DEBUG_LATE_TYPE_CHECK) {
                "lateTypeCheck -> $lateType2CheckResult${
                    ""
                }, allCoveredBySpecifiedInputs=$allCoveredBySpecifiedInputs${
                    ""
                }, allCoveredBySpecifiedInputsOrContext=$allCoveredBySpecifiedInputsOrContext${
                    ""
                }, can combine=${aliasedCall != null || nestingCall != null}${
                    ""
                }, contextUseful=$contextUseful"
            }

            return@checkNeedToLateTypeCall lateType2CheckResult
        }
    }

    private fun typeAssignmentCall(tree: CallTree) {
        val (_, left, right) = tree.children
        val name = (left as? LeftNameLeaf)?.content as ResolvedName?
        if (name == null) {
            ti.decide(
                tree,
                Decision(
                    InvalidType,
                    MkType.fn(listOf(), listOf(InvalidType, InvalidType), InvalidType),
                    explanations = listOf(
                        TypeReason(
                            LogEntry(Log.Error, MessageTemplate.MalformedAssignment, left.pos, listOf()),
                        ),
                    ),
                ),
            )
            fixupAssignmentCallee(tree)
            return
        }

        if (ti.isUndecided(right) && right is FunTree) {
            val wantedType = ti.binding(name)
            if (wantedType != null) {
                withType(
                    hackMapOldStyleToNew(wantedType),
                    fn = { _, sig, _ ->
                        preTypeFunTree(right, wantedSig = sig)
                    },
                    fallback = {},
                )
            }
        }

        console.groupIf(DEBUG, "Typing assignment $name") {
            var type = ti.decisionType(right)
            if (DEBUG) {
                console.log("Callee type=${tree.child(0).reifiedTypeContained?.type}")
            }
            var initializerIndex = -1
            val initInfo: InitializerInfo? =
                ti.initializerInfo[name].let { ii ->
                    // If this assignment is an initializer, fetch the initializer info bundle
                    initializerIndex = ti.typerPlan.initializers[name]?.indexOf(right) ?: -1
                    if (ii != null && initializerIndex >= 0) {
                        ii
                    } else {
                        null
                    }
                }

            if (type == null && isNullValueLeaf(right)) {
                if (initInfo != null) {
                    // For `null` values, we just store the fact that it can be null so that once we've
                    // got a complete type, we can mark it nullable.
                    initInfo.assignedNullable = true
                    // Nothing more we can do for this until the mask is full.
                    initInfo.checkedMask.set(initializerIndex)
                } else {
                    val typeFromName = ti.bindingsMap[name]
                    if (typeFromName != null) {
                        ti.decide(right, typeFromName)
                    }
                    type = ti.decisionType(right)
                }
            }

            if (type != null) {
                ti.decide(
                    tree,
                    Decision(
                        type,
                        variant = MkType.fn(
                            typeFormals = emptyList(),
                            valueFormals = listOf(type, type),
                            returnType = type,
                        ),
                    ),
                )
                initInfo?.checkedMask?.set(initializerIndex)
            }

            // Check whether tree was the last holdout among a group of initializers
            if (initInfo != null) {
                console.logIf(DEBUG) {
                    "Initializer countdown mask=${initInfo.checkedMask} of ${initInfo.initializers.size}"
                }
            }
            if (initInfo?.allChecked() == true) {
                ti.initializerInfo.remove(name)
                val initializers = initInfo.initializers
                val initializerTypes = buildSet {
                    initializers.mapNotNullTo(this) { ti.decisionType(it) }
                    if (isEmpty()) {
                        // If there are only unsolved constant initializers, use the
                        // declared type.
                        val declaredType = ti.binding(name)
                            ?: ti.sinkTypeOf(name)
                            ?: MkType.nominal(WellKnownTypes.neverTypeDefinition, listOf(WellKnownTypes.emptyType))
                        add(declaredType)
                    }
                }
                var combinedType = typeContext.simpleOr(initializerTypes)
                if (initInfo.assignedNullable && combinedType !is InvalidType) {
                    combinedType = MkType.nullable(combinedType)
                }
                console.logIf(DEBUG) {
                    "Inferred type for $name as $combinedType from initializer types $initializerTypes"
                }
                ti.bind(name, combinedType)
                val basics = Decision(combinedType)
                for (initializer in initializers) {
                    if (ti.isUndecided(initializer) && isNullValueLeaf(initializer)) {
                        ti.decide(initializer, basics)
                    }
                    val assignment = initializer.incoming!!.source as CallTree
                    if (ti.isUndecided(assignment) && ti.isDecided(initializer)) {
                        // initializer could be tree, but this won't recurse infinitely
                        // because we've settled on a type.
                        typeAssignmentCall(assignment)
                    }
                    val left = assignment.child(1) as? LeftNameLeaf
                    if (left != null && ti.isUndecided(left)) {
                        ti.decide(left, basics)
                    }
                }
            }
            fixupAssignmentCallee(tree)
        }
    }

    private fun fixupAssignmentCallee(tree: CallTree) {
        val callee = tree.child(0)
        val calleeType = ti.decisionType2(callee)
        if (calleeType == null || calleeType == functionType2) {
            val variant = ti.decision(tree)?.variant2
            if (variant != null) {
                ti.decide(callee, Decision(AdHocArrowTypes.definedTypeForSig(variant)))
            }
        }
    }

    private fun typeForConstructorVariants(
        typeReferencePos: Position,
        shapeAndVariants: Pair<TypeShape, List<MethodShape>>?,
    ): Pair<List<Signature2>, List<TypeReasonElement>> {
        if (shapeAndVariants == null) {
            val explanations = listOf(
                BecauseMalformedTypeReference(typeReferencePos),
            )
            return listOf<Signature2>() to explanations
        }
        val (shape, variants) = shapeAndVariants
        val explanations = mutableListOf<TypeReasonElement>()
        var sigs = variants.map { constructorShape ->
            constructorShape.descriptor
                ?: run {
                    explanations.add(
                        BecauseTypeInfoMissing(
                            pos = typeReferencePos,
                            missingInfo = constructorShape.name as ResolvedName,
                        ),
                    )
                    invalidSig
                }
        }
        if (sigs.isEmpty() && shape.abstractness == Abstractness.Abstract) {
            sigs = listOf(invalidSig)
            explanations.add(
                TypeReason(
                    LogEntry(
                        level = Log.Error,
                        template = MessageTemplate.CannotInstantiateAbstractType,
                        pos = typeReferencePos,
                        values = listOf(shape.name.displayName),
                    ),
                ),
            )
        }
        return sigs to explanations.toList()
    }

    private fun typeTypeAngleCall(tree: CallTree) {
        // The type angle call specializes a generic function,
        // but the result is the generic function.
        val generalType = ti.decisionType(tree.child(1))
        if (generalType != null) {
            val maybeBoundType = when (generalType) {
                is FunctionType -> when {
                    generalType.typeFormals.size == tree.size - 2 -> run bindings@{
                        val typeActuals = (2..<tree.size).map { kidIndex ->
                            tree.child(kidIndex).reifiedTypeContained?.type ?: return@bindings null
                        }
                        MkType.bindFormals(generalType, generalType.typeFormals.zip(typeActuals).toMap())
                    }
                    else -> null
                }
                else -> null
            } ?: generalType
            val decision = Decision(
                maybeBoundType,
                variant = MkType.fn(
                    typeFormals = emptyList(),
                    valueFormals = buildList {
                        add(generalType)
                        repeat(tree.size - 2) {
                            add(WellKnownTypes.typeType)
                        }
                    },
                    returnType = generalType,
                ),
            )
            ti.decide(tree, decision)
        } else {
            // Late-typed calls will revisit.
        }
    }

    private fun typeNotNullCall(tree: CallTree) {
        val generalType = ti.decisionType(tree.child(1))
        if (generalType != null) {
            val notNullType = excludeNull(generalType)
            val sig = NotNullFn.sig
            ti.decide(
                tree,
                Decision(
                    notNullType,
                    variant = typeFromSignature(sig),
                    bindings = mapOf(sig.typeFormals[0] to notNullType),
                ),
            )
        } else {
            // Late-typed calls will revisit.
        }
    }

    private fun preTypeFunTree(t: FunTree, wantedSig: Signature2? = null) {
        val parts = t.parts
        val contradictions = mutableListOf<TypeReasonElement>()
        val resultType: StaticType = run computeResultType@{
            if (parts == null) {
                contradictions.add(BecauseMalformedFunctionDefinition(t.pos))
                functionType
            } else {
                val superTypeEdges = parts.metadataSymbolMultimap[superSymbol] ?: emptyList()
                val superTypes = SuperTypeTree(
                    buildSet {
                        superTypeEdges.forEach {
                            val superType = it.target.reifiedTypeContained?.type
                            val problem = when {
                                superType == null ->
                                    BecauseUnresolvedTypeReference(it.target.pos, shortPseudoCode(it.target))
                                superType !is NominalType ->
                                    BecauseExpectedNamedType(it.target.pos, superType)
                                superType.definition !is TypeShape ->
                                    BecauseExpectedTypeShape(it.target.pos, superType)
                                else -> {
                                    add(superType)
                                    null
                                }
                            }
                            if (problem != null) { contradictions.add(problem) }
                        }
                    },
                )
                ignore(superTypes) // TODO: fold super types into function type.
                val valueDecls = parts.formals
                val returnDecl = parts.returnDecl
                val typeFormals = parts.typeFormals.map {
                    it.second ?: run {
                        // TODO: report malformed type formal
                        contradictions.add(BecauseMalformedTypeFormal(it.first.target.pos))
                        return@computeResultType InvalidType
                    }
                }

                fun typeForDeclOrNull(declTree: DeclTree): StaticType? {
                    val declParts = declTree.parts
                    return if (declParts == null) {
                        contradictions.add(BecauseMalformedParameterDeclaration(declTree.pos))
                        InvalidType
                    } else {
                        val typeTree = declParts.type?.target
                        if (typeTree == null) {
                            null
                        } else {
                            val reifiedType = typeTree.reifiedTypeContained
                            reifiedType?.type ?: run {
                                contradictions.add(
                                    BecauseUnresolvedFunctionSignaturePart(typeTree.pos),
                                )
                                InvalidType
                            }
                        }
                    }
                }

                val previousFunctionType = ti.decisionType(t) as? FunctionType
                    // Reuse a good return type for the function previously
                    // (during Type stage, and now we're in GenerateCodeStage).
                    ?: t.typeInferences?.type?.let { type ->
                        AdHocArrowTypes.reverseToSig(type)?.let { typeFromSignature(it) }
                    }
                val variants = listOfNotNull(wantedSig?.let { Callee(it, CalleePriority.Default) })
                val valueFormals = valueDecls.mapIndexed { declIndex, decl ->
                    val declParts = decl.parts!!
                    val name = declParts.name.content as ResolvedName
                    val explicitType = typeForDeclOrNull(decl)
                    val type = if (explicitType != null) {
                        explicitType
                    } else { // No declared type, so infer.
                        val inferredType = typeContext2.valueFormalTypeAt(variants, declIndex, null)
                            ?.let { hackMapNewStyleToOld(it) }
                            ?: previousFunctionType?.valueFormals?.getOrNull(declIndex)?.staticType
                            ?: anyValueType
                        if (ti.isUnbound(name)) {
                            ti.bind(name, inferredType)
                        }
                        inferredType
                    }
                    FunctionType.ValueFormal(
                        symbol = name.toSymbol(),
                        staticType = type,
                        isOptional = declParts.isOptional.elseTrue,
                    )
                }
                val lastRequiredIndex = valueFormals.indexOfLast { !it.isOptional }
                val firstOptionalIndex = valueFormals.indexOfFirst { it.isOptional }
                if (lastRequiredIndex >= 0 && firstOptionalIndex >= 0 && firstOptionalIndex < lastRequiredIndex) {
                    contradictions.add(
                        TypeReason(
                            LogEntry(
                                Log.Error,
                                MessageTemplate.OptionalArgumentTooEarly,
                                valueDecls[firstOptionalIndex].pos,
                                emptyList(),
                            ),
                        ),
                    )
                }
                val returnType = returnDecl?.let { typeForDeclOrNull(it) }
                    ?: wantedSig?.returnType2?.let { hackMapNewStyleToOld(it) }
                    ?: previousFunctionType?.returnType?.also {
                        contradictions.addAll(
                            ti.decision(t)?.explanations
                                ?: t.typeInferences!!.explanations,
                        )
                    }
                    ?: run {
                        // Default to TopType here, but provide errors for definitely missing return types.
                        // Constructors and setters get Void default provided in TypeDisambiguateMacro.
                        if (returnDecl != null && returnDecl.parts?.type == null) {
                            contradictions.add(
                                TypeReason(LogEntry(MessageTemplate.MissingReturnType, returnDecl.pos)),
                            )
                        }
                        TopType
                    }

                MkType.fnDetails(
                    typeFormals = typeFormals,
                    valueFormals = valueFormals,
                    returnType = returnType,
                )
            }
        }
        ti.decide(t, Decision(resultType, explanations = contradictions.toList()))
    }

    /**
     * Type [builtin][BuiltinName] and [exported][ExportedName] names from other modules.
     *
     * @return true if [t] was typed.
     */
    private fun preTypeNonLocalNames(t: NameLeaf): Boolean {
        val name = t.content as ResolvedName
        val type = typeForNonLocalName(name)
        val decision = when {
            type != null -> Decision(type)
            name is BuiltinName && env.declarationMetadata(name) == null ->
                // We really should know the type of free variables.
                Decision(
                    InvalidType,
                    explanations = listOf(BecauseNameUndeclared(t.pos, name)),
                )
            else -> null
        }
        if (decision != null) {
            ti.decide(t, decision)
        }
        return decision != null
    }

    private fun typeForNonLocalName(name: ResolvedName): Type2? = when (name) {
        is BuiltinName -> {
            val metadata = env.declarationMetadata(name)
            val reifiedType = TType.unpackOrNull(metadata?.reifiedType)
            if (reifiedType != null) {
                reifiedType.type2
            } else {
                val result = env[name, InterpreterCallback.NullInterpreterCallback]
                if (result is Value<*>) {
                    // TODO(tjp, frontend): Mike would like to revisit this handling of types for values. Discussion:
                    // - https://temperlang.slack.com/archives/D02SXMB2MJT/p1651184227932089
                    // - https://github.com/temperlang/temper/pull/613#discussion_r863200494
                    val valueType = type2ForValue(result)
                    when (valueType) {
                        functionType2 -> {
                            // Vague type, so give implicits a try for more detail.
                            val implicits = if (isProcessingCore) {
                                module.exports
                            } else {
                                CoreModule.module.exports!!
                            } ?: listOf()
                            val found = implicits.firstOrNull {
                                it.name.baseName.nameText == name.builtinKey
                            }
                            found?.typeInferences?.type
                        }
                        else -> null
                    } ?: valueType
                } else {
                    if (DEBUG) {
                        console.log("Could not find value for builtin $name")
                    }
                    null
                }
            }
        }
        is ExportedName -> {
            val exporter = name.origin as? ModuleNamingContext
            if (exporter != null && exporter.owner != module) {
                exporter.owner.exports?.first { it.name == name }?.typeInferences?.type
            } else {
                null
            }
        }
        else -> null
    }

    private fun preTypeValueLeaf(t: ValueLeaf) {
        typeForValue(t.content)?.let { type ->
            ti.decide(t, type)
        }
    }

    private fun typePreserveCall(tree: CallTree) {
        val reduced = tree.child(2)
        if (reduced is ValueLeaf && ti.isUndecided(reduced)) {
            preTypeValueLeaf(reduced)
        }
        val type = ti.decisionType(reduced)
        if (type != null) {
            ti.decide(
                tree,
                Decision(
                    type = type,
                    variant = MkType.fn(
                        typeFormals = emptyList(),
                        valueFormals = listOf(anyValueType, type),
                        returnType = type,
                    ),
                    bindings = mapOf(PreserveFn.sig.typeFormals[0] to type),
                ),
            )
        }
    }

    private fun constructorVariantsForTypeReference(typeRef: Tree): Pair<TypeShape, List<MethodShape>>? {
        // Assumes isConstructorReferenceCall(t)
        val reifiedType = typeRef.reifiedTypeContained
            ?: return null
        val nominalType = reifiedType.type as? NominalType ?: return null
        val shape = nominalType.definition as? TypeShape ?: return null
        return shape to shape.methods.mapNotNull {
            if (it.methodKind == MethodKind.Constructor) {
                it
            } else {
                null
            }
        }
    }

    /**
     * After we've solved type constraints, we still have some type structures that need to be
     * filled in.
     *
     * [LeftNameLeaf]s often appear in declarations, lexically before the uses which contribute
     * type information.
     *
     * We go back now, and use bindings to add type inferences there, which allows easy access
     * to the inferred types for declared elements.
     */
    private fun fillInBlanksAndRecheckAssignments(root: BlockTree) {
        TreeVisit.startingAt(root)
            .forEachContinuing { t ->
                if (t is NameLeaf && ti.isUndecided(t)) {
                    val name = t.content as ResolvedName
                    val type = ti.binding(name)
                    ti.decide(
                        t,
                        type?.let { Decision(it) }
                            ?: Decision(
                                InvalidType,
                                explanations = listOf(BecauseTypeInfoMissing(t.pos, name)),
                            ),
                    )
                } else if (t is CallTree && isAssignment(t)) {
                    // If the assignment is a value for which we cannot compute a result, use the
                    // context type.
                    val (_, left, right) = t.children
                    if (right is ValueLeaf) {
                        val copyTypeRightward = when (right.content.typeTag) {
                            TNull -> ti.decisionType(right).let {
                                it == null || it.isNullType
                            }
                            else -> false
                        }
                        if (copyTypeRightward) {
                            val leftType = ti.decisionType2(left)
                            if (leftType != null && !leftType.mentionsInvalid) {
                                val rightExplanations =
                                    ti.decision(right)?.explanations ?: listOf()
                                ti.decide(right, Decision(leftType, explanations = rightExplanations))
                                if (ti.decisionType(t).let { it == null || it.isNullType }) {
                                    ti.decide(
                                        t,
                                        ti.decision(t)?.copy(type = leftType)
                                            ?: assignmentDecision(leftType = leftType),
                                    )
                                }
                            }
                        }
                    }

                    // An assignment's type is the type of its right side, but there's also a
                    // requirement that the right be a subtype of the left.
                    // Checking this here means that we don't eliminate failure branches for
                    // guards that we shouldn't.
                    val leftType = ti.decisionType2(left)
                    val rightType = ti.decisionType2(right)?.let { excludeBubble(it) }
                    if (
                        ti.decisionType(t) == null && leftType != null && rightType != null &&
                        typeContext2.isSubType(rightType, leftType) && !leftType.mentionsInvalid
                    ) {
                        ti.decide(t, assignmentDecision(leftType = leftType))
                    }
                    val type = ti.decisionType(t)
                    if (
                        type == null || !type.mentionsInvalid && (
                            leftType == null || rightType == null ||
                                !(
                                    typeContext2.isSubType(rightType, leftType) ||
                                        isAllowedVoidAssignment(leftType, right)
                                    )
                            )
                    ) {
                        val rightTypeOrInvalid = rightType ?: invalidType2
                        val contradictions =
                            (ti.decision(t)?.explanations ?: emptyList()) +
                                becauseIllegalAssignment(
                                    t.pos,
                                    leftType ?: invalidType2,
                                    rightTypeOrInvalid,
                                )
                        if (DEBUG) {
                            console.group("Invalid Assignment") {
                                console.warn(
                                    "$leftType does not extend $rightType, invalidating $type",
                                )
                                t.toPseudoCode(console.textOutput)
                            }
                        }
                        val decisionWithError = ti.decision(t)?.let {
                            it.copy(explanations = it.explanations + contradictions)
                        } ?: Decision(
                            invalidType2,
                            variant = Signature2(
                                returnType2 = rightTypeOrInvalid,
                                hasThisFormal = false,
                                requiredInputTypes = listOf(rightTypeOrInvalid, rightTypeOrInvalid),
                            ),
                            bindings = emptyMap(),
                            explanations = contradictions,
                        )
                        ti.decide(t, decisionWithError)
                    }
                } else if (t is DeclTree) {
                    postTypeDeclTree(t)
                }
            }
            // Make sure we fill in left names before looking at assignments
            .visitPostOrder()
    }

    /**
     * Use type information to do several things:
     *
     * 1. eliminate unnecessary RTTI checks
     * 2. remove extensions from DotHelpers that do not use them and
     *    replace calls of DotHelpers that do with references to the extension.
     *
     * Each of these steps removes instructions which were auto-inserted earlier.
     *
     * 1. removes redundant checks for `.is` and `.as` pseudo methods exploded
     *    by MagicSecurityDust.  For example, null checks when the source expression
     *    is known not to be null.
     * 2. removes extensions that are delaying adjusting dot helpers introduced
     *    by DotOperationDesugarer in case they're needed
     */
    private fun rewriteUsingTypeInformation(
        root: BlockTree,
    ) {
        // casts or runtime checks inserted by prior passes which type information
        // indicates are known at compile time.
        val nullOps = mutableListOf<Pair<CallTree, NullOpKind>>()
        val dotHelperCalls = mutableListOf<CallTree>()

        TreeVisit.startingAt(root)
            .forEachContinuing { t ->
                // Store information so that we can do type-dependent optimizations after solving
                // the rest of the tree.
                if (t !is CallTree) { return@forEachContinuing }
                if (isNullCheck(t)) {
                    nullOps.add(t to NullOpKind.IsNull)
                } else if (isNotNullCall(t)) {
                    nullOps.add(t to NullOpKind.NotNull)
                } else if (isDotHelperCall(t)) {
                    dotHelperCalls.add(t)
                }
            }
            // Visit deeper first so that mutations do not prevent covering all.
            .visitPostOrder()

        for ((nullOpCall, nullOpKind) in nullOps) {
            when (nullOpKind) {
                NullOpKind.IsNull -> simplifyNullCheck(nullOpCall)
                NullOpKind.NotNull -> simplifyNotNull(nullOpCall)
            }
        }

        for (dotHelperCall in dotHelperCalls) {
            val dotHelper = dotHelperCall.child(0).functionContained as DotHelper
            simplifyDotHelper(
                dotHelperCall,
                dotHelper,
                typeForDotHelper(dotHelperCall, dotHelper).typedCandidates,
                typeContext2,
            ) { tree ->
                fun retype(t: Tree) {
                    t.children.forEach { retype(it) }
                    if (ti.isUndecided(t)) {
                        typeSubTree(t)
                    }
                }
                retype(tree)
                storeDecisionsInTree(tree, skipStored = true)
            }
        }
    }

    private fun fixupCalleeType(t: CallTree): ITypedVariants? {
        val callee = t.childOrNull(0) ?: return null
        val callable = if (isTypeAngleCall(callee)) {
            callee.childOrNull(1)
        } else {
            callee
        }?.functionContained

        val variants: ITypedVariants = when (callable) {
            BuiltinFuns.getpFn -> typeForGetp(t)
            BuiltinFuns.setpFn -> typeForSetp(t)
            is GetStaticOp -> typeForGets(t, callable)
            is RttiCheckFunction -> typeForRttiCheck(t, callable)
            BuiltinFuns.commaFn -> typeForComma(t)
            is DotHelper -> typeForDotHelper(t, callable)
            is NAryFn -> typeForNAryFun(t, callable)
            else -> null
        } ?: return null

        val explanations =
            (ti.decision(t)?.explanations ?: emptyList()) + variants.reasons
        if (variants !is SigVariants || variants.reasons.isNotEmpty()) {
            val fixedType = if (variants.fnTypes.size == 1) {
                variants.fnTypes[0]
            } else {
                functionType
            }
            if (DEBUG) {
                console.group(
                    "Fixed callee type of ${
                        abbreviate(t.toLispy())
                    } from ${ti.decisionType(callee)} to $fixedType",
                ) {
                    variants.reasons.forEach {
                        console.log("- $it")
                    }
                }
            }
            if (isPreserveCall(callee)) {
                check(callee is CallTree)
                val reduced = callee.child(2) as ValueLeaf
                ti.decide(reduced, Decision(fixedType, explanations = explanations))
                ti.clearDecision(callee)
                typePreserveCall(callee)
            } else {
                check(callee is ValueLeaf)
                ti.decide(callee, Decision(fixedType, explanations = explanations))
            }
        }
        return variants
    }

    private fun fixupCalleeTypePost(
        call: CallTree,
        sig: Signature2?,
    ) {
        if (sig == null) { return }
        val callee = call.childOrNull(0) ?: return
        if (ti.decision(callee)?.type2 == functionType2) {
            if (New == callee.functionContained) {
                // Make sure any bubbliness for the constructor is reflected in the
                // callee type, so that the Weaver can recognize bubbly callee's and
                // make sure their call is in statement position.
                val adjustedForNew = sig.copy(
                    hasThisFormal = false,
                    requiredInputTypes = buildList {
                        // New calls have their type constructed as an argument.
                        add(typeType2)
                        addAll(sig.requiredInputTypes)
                    },
                )
                ti.decide(callee, typeFromSignature(adjustedForNew))
            }
        }
    }

    private fun typeForGetp(t: CallTree): TypedVariants {
        if (t.size != GETP_ARITY + 1) {
            return TypedVariants(
                listOf(InvalidType),
                listOf(BecauseMalformedSpecialCall(t.pos, t)),
            )
        }
        val propertyReference = t.child(1)
        val thisArg = t.child(2)
        val thisType = ti.decisionType(thisArg)
        val propertyReferenceType = ti.decisionType(propertyReference) ?: InvalidType
        val fnType = MkType.fn(
            typeFormals = emptyList(),
            valueFormals = listOf(
                propertyReferenceType,
                thisType ?: InvalidType,
            ),
            returnType = propertyReferenceType,
        )
        return TypedVariants(listOf(fnType), listOf())
    }

    private fun typeForSetp(t: CallTree): TypedVariants {
        if (t.size != SETP_ARITY + 1) {
            return TypedVariants(
                listOf(InvalidType),
                listOf(BecauseMalformedSpecialCall(t.pos, t)),
            )
        }
        val (_, propertyArg, thisArg, newValueArg) = t.children

        val problems = mutableListOf<TypeReasonElement>()

        val thisType = ti.decisionType(thisArg)
            ?: invalidBecauseMissingType(thisArg, "this").let { (explanation, t) ->
                problems.add(explanation)
                t
            }

        // TODO: consolidate this left pulling for all assignment like calls, or just
        // treat assignments and setP calls as possibly intertwining.
        if (ti.isUndecided(newValueArg) && isNullValueLeaf(newValueArg)) {
            // Copy the type from the left to the right if we've got an underspecified constant.
            val propertyName = propertyArg.nameContained as? ResolvedName
            val typeShape = ((thisType as? NominalType)?.definition as? TypeShape)
            val property = typeShape?.properties?.find { it.name == propertyName }
            val propertyType = property?.descriptor?.let { hackMapNewStyleToOld(it) }
            if (propertyType?.mentionsInvalid == false) {
                ti.decide(newValueArg, propertyType)
            }
        }

        val rightType = ti.decisionType(newValueArg)
            ?: invalidBecauseMissingType(newValueArg, "value").let { (explanation, t) ->
                problems.add(explanation)
                t
            }
        val fnType = MkType.fn(
            typeFormals = emptyList(),
            valueFormals = listOf(
                TopType,
                thisType,
                rightType,
            ),
            returnType = rightType,
        )
        return TypedVariants(listOf(fnType), problems.toList())
    }

    private fun typeForGets(
        t: CallTree,
        callable: GetStaticOp,
    ): ITypedVariants {
        if (t.size != GETS_ARITY + 1) {
            return TypedVariants(listOf(InvalidType), listOf(BecauseMalformedSpecialCall(t.pos, t)))
        }

        // Could also extract callee here, but we pass it in above because easy enough.
        val typeArg = t.child(1)
        val symbolArg = t.child(2)

        val reifiedType = typeArg.valueContained?.let { asReifiedType(it) }
            ?: return TypedVariants(
                listOf(InvalidType),
                listOf(BecauseUnresolvedTypeReference(typeArg.pos, shortPseudoCode(typeArg))),
            )
        val receiverType = reifiedType.type
        val memberName = symbolArg.symbolContained
            ?: return TypedVariants(listOf(InvalidType), listOf(BecauseMalformedSpecialCall(t.pos, t)))
        val member = DotMember(memberName)
        return typeForGets(t.pos, typeArg.pos, receiverType, member, emptyList(), callable)
    }

    private fun filterStaticExtensionsByReceiverType(
        receiverType: StaticType,
        staticExtensions: Iterable<StaticExtensionResolution>,
    ): List<StaticExtensionResolution> {
        val applicableExtensions = staticExtensions.filter { extension ->
            val extensionReceiverTypes = ti.extensionReceiverTypes(extension.resolution)
            extensionReceiverTypes.any { typeContext.isSubType(receiverType, it) }
        }

        @Suppress("ControlFlowWithEmptyBody")
        if (applicableExtensions.size > 1) {
            // TODO: Maybe eliminate resolutions whose receiver type is a strict super-type of
            // the others, and whose argument types are equivalent.

            // For example, if we have two extensions like the below, we can
            // eliminate the second because the argument types are equivalent,
            // and the receiver type (String?) is a strict super-type of
            // the other's receiver type (String).
            //
            //    @staticExtension(String, "f")
            //    let stringF(i: Int): Void { ... }
            //
            //    @staticExtension(String?, "f")
            //    let stringOrNullF(i: Int): Void { ... }
            //
            // Also, prefer an explicitly parameterized type to a bare type.
            // In the below, stringListF would not apply to a List<Int32> the
            // way the first would, but where we've got explicit type hints,
            // prefer them.
            //
            //    @staticExtension(List, "f")
            //    let listF(): Void { ... }
            //
            //    @staticExtension(List<String>, "f")
            //    let stringListF(): Void { ... }
        }
        return applicableExtensions
    }

    private fun typeForGets(
        pos: Position,
        receiverTypePos: Position,
        receiverType: StaticType,
        member: Member,
        extensions: List<StaticExtensionResolution>,
        callable: GetStaticOp,
        expectSymbolArg: Boolean = true,
        curry: Boolean = true,
    ): TypedMembersAndExtensions {
        val typeShape = (receiverType as? NominalType)?.definition as? TypeShape

        val memberShape = (member as? DotMember)?.dotName?.let { memberName ->
            typeShape?.staticProperties?.firstOrNull {
                it.symbol == memberName && callable.canSee(it)
            }
        }

        val applicableExtensions =
            filterStaticExtensionsByReceiverType(receiverType, extensions)

        if (memberShape == null && applicableExtensions.isEmpty()) {
            // If we have no applicable extensions, then explain any problems with the
            // receiver type or missing members.
            return TypedMembersAndExtensions(
                listOf(InvalidType),
                listOf(
                    if (typeShape == null) {
                        BecauseExpectedNamedType(receiverTypePos, receiverType)
                    } else {
                        // Errors should be rare, so just spend a second pass to check
                        // if we had any name matches at all.
                        if (member is DotMember && typeShape.staticProperties.any { it.symbol == member.dotName }) {
                            BecauseCannotAccessMembers(pos, member, setOf(typeShape))
                        } else {
                            BecauseNoSuchMember(pos, member, setOf(typeShape))
                        }
                    },
                ),
                receiverType,
                listOf(),
            )
        }

        val variants = mutableListOf<StaticType>()
        val resolutions = mutableListOf<Pair<StaticType, Either<VisibleMemberShape, ExtensionResolution>>>()
        fun addVariant(simpleType: StaticType, r: Either<VisibleMemberShape, ExtensionResolution>) {
            val extraArgs = listOfNotNull(
                Types.type.type,
                if (expectSymbolArg) Types.symbol.type else null,
            )
            val getSType = if (curry) {
                MkType.fn(
                    typeFormals = emptyList(),
                    valueFormals = extraArgs,
                    returnType = simpleType,
                )
            } else {
                fun prefix(t: StaticType): StaticType = when (t) {
                    is AndType -> MkType.and(t.members.map(::prefix))
                    is FunctionType -> MkType.fnDetails(
                        t.typeFormals,
                        extraArgs.map { FunctionType.ValueFormal(null, it) } + t.valueFormals,
                        t.returnType,
                    )
                    else -> InvalidType
                }
                prefix(simpleType)
            }
            variants.add(getSType)
            resolutions.add(getSType to r)
        }

        if (memberShape != null) {
            val memberDescriptor = memberShape.descriptor
                ?: return TypedMembersAndExtensions(
                    listOf(InvalidType),
                    listOf(BecauseTypeInfoMissing(pos, memberShape.name as ResolvedName)),
                    receiverType,
                )
            val memberType = when (memberDescriptor) {
                is Signature2 -> typeFromSignature(memberDescriptor)
                is Type2 -> hackMapNewStyleToOld(memberDescriptor)
            }
            addVariant(memberType, Either.Left(memberShape))
        }

        for (extension in applicableExtensions) {
            val extensionType = typeForExtensionResolution(pos, extension)
                ?: return TypedMembersAndExtensions(
                    listOf(InvalidType),
                    listOf(BecauseTypeInfoMissing(pos, extension.resolution)),
                    receiverType,
                )
            addVariant(extensionType, Either.Right(extension))
        }

        // The callee type is a tad different
        return TypedMembersAndExtensions(
            variants,
            listOf(),
            receiverType,
            resolutions.toList(),
        )
    }

    private fun typeForRttiCheck(call: CallTree, callable: RttiCheckFunction): TypedVariants {
        val problems = mutableListOf<TypeReasonElement>()

        var types: List<StaticType> = callable.sigs?.map { typeFromSignature(it) }
            ?: listOf(InvalidType)

        // We just use the signatures for the type as normal.
        // But we do double-check that the right hand argument has resolved to a type value.

        val targetTypeTree = call.childOrNull(2)
        val reifiedType = targetTypeTree?.reifiedTypeContained
        if (reifiedType == null) {
            problems.add(
                BecauseUnresolvedTypeReference(
                    call.childOrNull(2)?.pos ?: call.pos.rightEdge,
                    shortPseudoCode(targetTypeTree),
                ),
            )
        }

        if (call.size != AS_ARITY) {
            problems.add(becauseArityMismatch(call.pos, 2))
        }

        if (problems.isNotEmpty()) {
            types = listOf(InvalidType)
        }

        return TypedVariants(types, problems.toList())
    }

    private sealed interface ITypedVariants {
        val fnTypes: List<StaticType>
        val reasons: List<TypeReasonElement>
        operator fun component1() = fnTypes
        operator fun component2() = reasons
    }

    private data class TypedVariants(
        override val fnTypes: List<StaticType>,
        override val reasons: List<TypeReasonElement>,
    ) : ITypedVariants

    private data class TypedMembersAndExtensions(
        override val fnTypes: List<StaticType>,
        override val reasons: List<TypeReasonElement>,
        val receiverType: StaticType,
        /** For each variant, the associated member shape or extension function name. */
        val typedCandidates: List<Pair<StaticType, Either<VisibleMemberShape, ExtensionResolution>>> = emptyList(),
    ) : ITypedVariants

    private class SigVariants(
        val sigs: List<Signature2>,
        override val reasons: List<TypeReasonElement>,
    ) : ITypedVariants {
        override val fnTypes: List<StaticType> get() =
            error("use sigs which is not deprecated")
    }

    private fun typeForDotHelper(
        t: CallTree,
        dotHelper: DotHelper,
    ): TypedMembersAndExtensions {
        console.groupIf(DEBUG, "typeForDotHelper") {
            val memberAccessor = dotHelper.memberAccessor
            if (DEBUG) {
                console.log(t.toLispy())
                console.log("memberAccessor=$memberAccessor")
            }

            val thisArg = t.child(1 + memberAccessor.firstArgumentIndex)
            val member = dotHelper.member

            // A DotHelper with a static type receiver should turn into either a
            // call to getStatic or a call of a @staticExtension function.
            // If thisArg is a type expression, then this dotHelper probably represents
            // a syntactic static member reference which might resolve against an
            // @staticExtension declaration.
            // Delegate to the handler for getStatic special calls.
            val possibleStaticTypeReceiver = thisArg.reifiedTypeContained?.type
            if (possibleStaticTypeReceiver != null) {
                if (memberAccessor is SetMemberAccessor) {
                    // `C.n = x`.  There is no static counterpart to a setter, and typing
                    // this as a read below would let the assignment through to backends
                    // as a property write on the type value.
                    return@typeForDotHelper TypedMembersAndExtensions(
                        listOf(InvalidType),
                        listOf(BecauseStaticMemberNotAssignable(t.pos, member, possibleStaticTypeReceiver)),
                        possibleStaticTypeReceiver,
                    )
                }
                if (DEBUG) {
                    console.log("Typing ${toStringViaTokenSink { dotHelper.renderTo(it) }} as if gets")
                }

                return@typeForDotHelper typeForGets(
                    pos = t.pos,
                    receiverTypePos = thisArg.pos,
                    receiverType = possibleStaticTypeReceiver,
                    member = member,
                    extensions = dotHelper.extensions.filterIsInstance<StaticExtensionResolution>(),
                    callable = BuiltinFuns.getsFn,
                    // `gets` expects the member name as an arg, but that's built into the dot helper
                    expectSymbolArg = false,
                    // calls to statics are reads of the static followed by a call to it.
                    curry = false,
                )
            }

            var includeInvalid = false
            fun findNominalTypes(type: StaticType, out: MutableSet<NominalType>) {
                when (type) {
                    is NominalType -> {
                        when (val definition = type.definition) {
                            is TypeShape -> out.add(type)
                            is TypeFormal -> {
                                definition.upperBounds.forEach { findNominalTypes(it, out) }
                            }
                        }
                    }
                    TopType -> out.add(anyValueType)
                    BubbleType -> Unit
                    InvalidType -> includeInvalid = true
                    is OrType -> {
                        // Find common super-type
                        val memberNominalTypes = mutableSetOf<NominalType>()
                        type.members.forEach { findNominalTypes(it, memberNominalTypes) }
                        if (memberNominalTypes.isNotEmpty()) {
                            findNominalTypes(typeContext.leastCommonSuperType(memberNominalTypes), out)
                        }
                    }
                    is AndType -> {
                        type.members.forEach {
                            findNominalTypes(it, out)
                        }
                    }
                    is FunctionType -> {
                        out.add(functionType)
                    }
                }
            }

            val thisType = ti.decisionType(thisArg)
            if (DEBUG) {
                console.log("thisType=$thisType")
            }

            val thisVariants = mutableSetOf<NominalType>()
            thisType?.let { findNominalTypes(it, thisVariants) }
            if (DEBUG) {
                console.log("thisVariants=$thisVariants")
            }

            // Relates `this` variants to depths so that we can prefer method resolutions that are shallower.
            val allThisVariants = mutableMapOf<NominalType, Int>()
            fun explodeThisType(thisVariant: NominalType, depth: Int) {
                if (thisVariant in allThisVariants) {
                    return
                }
                allThisVariants[thisVariant] = depth
                val definition = thisVariant.definition
                definition.upperBounds.forEach { superTypeUnbound ->
                    val typeMapper = typeBindingMapper(thisVariant)
                    if (typeMapper != null) {
                        explodeThisType(typeMapper(superTypeUnbound) as NominalType, depth + 1)
                    } else {
                        includeInvalid = true
                    }
                }
            }
            thisVariants.forEach { explodeThisType(it, 0) }
            if (DEBUG) {
                console.log("allThisVariants=$allThisVariants")
            }

            // TODO: consolidate this with AccessibleFilter
            val useMember: (VisibleMemberShape) -> MemberUsage2 = { memberShape ->
                // Either it's public or we're reading from within the class definition.
                // TODO: check protected vs private.  This is sensitive to whether something is
                // reached directly or via super-type walking above.
                console.groupIf(DEBUG, "filtering") {
                    if (DEBUG) {
                        console.log("filteree: $memberShape")
                    }
                    val visible = when {
                        memberShape.visibility == Visibility.Public -> true
                        // Through `this` or another instance alike, a private member is visible
                        // only within the type that declares it, not in its subtypes.
                        memberAccessor is InternalMemberAccessor -> {
                            // Check the lexical context type vs the member subject type, since we have both here now.
                            val enclosingTypeArg = t.child(1 + memberAccessor.enclosingTypeIndexOrNegativeOne)
                            val enclosingTypeDef = enclosingTypeArg.reifiedTypeContained?.type2?.definition
                            // TODO Convert known externals later to external as a clarification/optimization?
                            enclosingTypeDef == memberShape.enclosingType
                        }
                        else -> false
                    }
                    val compatible = when (memberAccessor) {
                        is GetMemberAccessor ->
                            memberShape is PropertyShape ||
                                (memberShape is MethodShape && memberShape.methodKind == MethodKind.Getter)
                        // TODO: method or constructor references
                        is SetMemberAccessor ->
                            (memberShape is PropertyShape && memberShape.hasSetter) ||
                                (memberShape is MethodShape && memberShape.methodKind == MethodKind.Setter)
                        is CallMemberAccessor ->
                            memberShape is MethodShape &&
                                // TODO: call of value of property with function type via getter
                                memberShape.methodKind == MethodKind.Normal
                    }
                    if (DEBUG) {
                        console.log("visible=$visible, compatible=$compatible")
                    }
                    when {
                        compatible && visible -> MemberUsage2.Good
                        !compatible && visible -> MemberUsage2.Incompatible
                        compatible && !visible -> MemberUsage2.Invisible
                        else -> MemberUsage2.IncompatibleAndInvisible
                    }.also { usage ->
                        if (DEBUG) {
                            console.log("memberUsage <- $usage")
                        }
                    }
                }
            }

            val members = mutableListOf<Pair<NominalType, VisibleMemberShape>>()
            val rejectedMemberHolders = mutableSetOf<TypeShape>()
            val acceptedMemberHolders = mutableSetOf<TypeShape>()
            // Track specific match cases with vars for error messaging.
            // Hopefully more efficient than generating additional intermediate filtered lists or other objects.
            var anyMatchedSymbol = false

            @Suppress("ASSIGNED_BUT_NEVER_ACCESSED_VARIABLE") // Used but Kotlin thinks it isn't. (?!?)
            var anyMatchedUsage = false
            fun processMembers(
                thisVariant: NominalType,
                typeShape: TypeShape,
                memberMatches: (memberShape: MemberShape) -> Boolean = {
                    it is VisibleMemberShape && member.matches(it, false)
                },
            ) {
                typeShape.members.forEach { member ->
                    if (member is VisibleMemberShape && memberMatches(member)) {
                        anyMatchedSymbol = true
                        val usage = useMember(member)
                        if (usage == MemberUsage2.Good) {
                            acceptedMemberHolders.add(typeShape)
                            members.add(thisVariant to member)
                        } else {
                            rejectedMemberHolders.add(typeShape)
                            when (usage) {
                                MemberUsage2.Incompatible, MemberUsage2.IncompatibleAndInvisible -> {
                                    // No usage compatibility here.
                                }
                                else -> anyMatchedUsage = true
                            }
                        }
                    } else {
                        rejectedMemberHolders.add(typeShape)
                    }
                }
            }
            for ((thisVariant, _) in allThisVariants) {
                val typeShape = thisVariant.definition as TypeShape
                if (DEBUG) {
                    console.log("$thisVariant has members ${typeShape.members}")
                }
                processMembers(thisVariant, typeShape)
            }
            if (!anyMatchedSymbol && member is DotMember) {
                // No actual member had the right symbol, so check for overloads.
                // Checking for overloads only on actual member symbol fails should make the common case faster.
                // TODO Permit overloads with an actual matching member also?
                // TODO If not, validate against that somewhere else.
                for ((thisVariant, _) in allThisVariants) {
                    val typeShape = thisVariant.definition as TypeShape
                    processMembers(thisVariant, typeShape) {
                        matchesOverload(member.dotName, it)
                    }
                }
            }
            // filter out masked member variants because overrides may narrow a signature.
            val memberTypesGrouped = mutableMapOf<NominalType, MutableSet<VisibleMemberShape>>()
            members.forEach { (nominalType, memberShape) ->
                memberTypesGrouped.putMultiSet(nominalType, memberShape)
            }
            filterOutMaskedMembers(memberTypesGrouped) // Who is that masked method?!?  Don't care.
            // Finally, if we've got two methods that have identical signatures (modulo this-type),
            // filter out the deeper ones.
            // This has the effect of providing a single reliable resolution when we've got not-quite-diamond
            // methods:
            //    interface I              { f(): Void { console.log("I.f()") } }
            //    interface J extends I    {}
            //    interface K              { f(): Void { console.log("K.f()") } }
            //    class C     extends J, K {}
            // Here, C extends K via a shorter path than I, so K.f() is the implementation.
            // Filtering out I.f() allows us to avoid confusing the type solver with
            // irrelevant overloads.
            filterOutDeeperMembers(memberTypesGrouped, allThisVariants, typeContext2)

            // We need to, after typing, decide whether a DotHelper with extensions should use one
            // of the regular members or one of the extensions.
            // We recall this later to get that relationship between extensions and members.
            val variants = mutableListOf<Pair<StaticType, Either<VisibleMemberShape, ExtensionResolution>>>()
            val explanations = mutableListOf<TypeReasonElement>()
            memberTypesGrouped.forEach { (nominalType, memberShapes) ->
                // If we have a getter or setter, prefer that to any property type
                val hasMethod = memberShapes.any { it is MethodShape }

                val mapper = typeBindingMapper(nominalType)
                if (mapper == null) {
                    includeInvalid = true
                } else {
                    for (memberShape in memberShapes) {
                        if (memberShape is PropertyShape && hasMethod) { continue }
                        val memberShapeType: StaticType? = memberShape.descriptor?.let {
                            when (it) {
                                is Signature2 -> typeFromSignature(it)
                                is Type2 -> hackMapNewStyleToOld(it)
                            }
                        }
                        if (memberShapeType != null) {
                            // If we've got a property shape, as for an abstract property declared in an interface
                            // without explicit getters or setters, adapt that property's shape to a method like
                            // shape.
                            val asMethodType = when (memberShape) {
                                is PropertyShape -> {
                                    // Skip containing types here because those aren't really args.
                                    if (memberAccessor is SetMemberAccessor) {
                                        MkType.fn(
                                            typeFormals = emptyList(),
                                            valueFormals = listOfNotNull(nominalType, memberShapeType),
                                            returnType = Types.void.type,
                                        )
                                    } else {
                                        check(memberAccessor is GetMemberAccessor)
                                        MkType.fn(
                                            typeFormals = emptyList(),
                                            valueFormals = listOfNotNull(nominalType),
                                            returnType = memberShapeType,
                                        )
                                    }
                                }
                                is MethodShape -> memberShapeType
                                is StaticPropertyShape -> error(memberShape)
                            }
                            variants.add(mapper(asMethodType) to Either.Left(memberShape))
                        } else {
                            explanations.add(
                                BecauseTypeInfoMissing(
                                    t.pos,
                                    memberShape.name as ResolvedName,
                                ),
                            )
                            includeInvalid = true
                        }
                    }
                }
            }
            dotHelper.extensions.forEach { extensionResolution ->
                if (extensionResolution is StaticExtensionResolution) {
                    // StaticExtensionResolutions are handled elsewhere by typing
                    // DotHelper operations where the first argument is a type expression
                    // as if they were getStatic resolutions.
                    return@forEach
                }
                val extensionType = typeForExtensionResolution(t.pos, extensionResolution)
                if (extensionType != null) {
                    variants.add(extensionType to Either.Right(extensionResolution))
                } else {
                    explanations.add(BecauseTypeInfoMissing(t.pos, extensionResolution))
                    includeInvalid = true
                }
            }
            if (member is OperatorMember) {
                // An operator's DotHelper carries every builtin implementation of that
                // operator: `_==_` has ones for Int32, Int64, Float64, String and Boolean.
                // Those that cannot take the left operand are not candidates.  Keeping them
                // means that when nothing applies, the type solver reports a mismatch against
                // whichever came first, `(Int32, Int32) -> Boolean` for two class instances,
                // instead of the real problem: the operand's type has no such operator.
                variants.removeAll { (variantType, resolution) ->
                    resolution is Either.Right &&
                        !operatorExtensionAppliesTo(variantType, thisType)
                }
            }

            if (variants.isEmpty()) {
                val filteredOut = (rejectedMemberHolders - acceptedMemberHolders).toSet()
                explanations.add(
                    if (anyMatchedSymbol) {
                        if (anyMatchedUsage) {
                            // Use privacy message only for cases where we have a full match otherwise.
                            // No need to inundate.
                            BecauseCannotAccessMembers(t.pos, member, filteredOut)
                        } else {
                            BecauseNoMemberCompatible(t.pos, member, filteredOut)
                        }
                    } else {
                        // When we have no reference types, show the core types we started with.
                        val typeShapes = when (filteredOut.isNotEmpty()) {
                            true -> filteredOut
                            false -> allThisVariants.keys.map {
                                // Up above, we already cast each definition as TypeShape, so should work here, too.
                                it.definition as TypeShape
                            }.toSet()
                        }
                        if (typeShapes.isEmpty() && thisType is InvalidType?) {
                            // We don't know where to find the member so no need to mention it.
                            TypeReason(
                                LogEntry(
                                    Log.Error,
                                    MessageTemplate.MissingType,
                                    thisArg.pos,
                                    listOf("subject of $member"),
                                ),
                            )
                        } else if (member is OperatorMember && thisType != null) {
                            BecauseNoSuchOperator(t.pos, member, thisType)
                        } else {
                            BecauseNoSuchMember(t.pos, member, typeShapes)
                        }
                    },
                )
                includeInvalid = true
            }
            val variantTypes = buildSet {
                for ((variantType, _) in variants) {
                    add(variantType)
                }
                if (includeInvalid) {
                    add(InvalidType)
                }
            }
            if (DEBUG) {
                console.group("thisVariants") {
                    thisVariants.forEach {
                        console.logTokens(it)
                    }
                }
                console.group("members") {
                    memberTypesGrouped.forEach { (thisType, members) ->
                        console.group("$thisType") {
                            members.forEach {
                                console.log("$it")
                            }
                        }
                    }
                }
                console.group("variants") {
                    for ((variantType, resolution) in variants) {
                        console.log("- $variantType: $resolution")
                    }
                }
            }

            return@typeForDotHelper TypedMembersAndExtensions(
                fnTypes = variantTypes.toList(),
                reasons = explanations.toList(),
                receiverType = thisType ?: InvalidType,
                typedCandidates = variants.toList(),
            )
        }
    }

    private fun typeForNAryFun(t: CallTree, fn: NAryFn): ITypedVariants {
        // If we have a signature like strCat's
        // `(optional String) -> String`
        // and the call takes three arguments, explode the signature's actuals to
        // `(String, String, String) -> String`.

        var nArgs = 0
        val limit = t.size
        var i = 1
        while (i < limit) {
            if (i + 1 < limit && t.child(i).symbolContained != null) {
                i += 1
            }
            i += 1
            nArgs += 1
        }

        val extraInputType = fn.extraInputType
        val adjustedSigs: List<Signature2> = fn.sigs.map { sig ->
            val nRequired = sig.requiredInputTypes.size

            val requiredInputTypes = buildList {
                // TODO: do we need to do anything special for \type ElementType in listify calls?
                addAll(sig.requiredInputTypes)
                repeat(nArgs - nRequired) {
                    add(extraInputType)
                }
            }

            sig.copy(
                requiredInputTypes = requiredInputTypes,
                optionalInputTypes = listOf(),
            )
        }
        return SigVariants(adjustedSigs, listOf())
    }

    private fun matchesOverload(symbol: Symbol, member: MemberShape): Boolean {
        return (member.metadata[overloadSymbol] ?: listOf()).any { v ->
            symbol.text == TString.unpackOrNull(v)
        }
    }

    /**
     * False when [extensionType] is a non-generic function whose first parameter cannot
     * accept [receiverType].  True whenever that is not known, so that an extension is
     * only ruled out on a definite mismatch.
     */
    private fun operatorExtensionAppliesTo(extensionType: StaticType, receiverType: StaticType?): Boolean {
        if (receiverType == null || receiverType.mentionsInvalid) { return true }
        val fnType = extensionType as? FunctionType ?: return true
        if (fnType.typeFormals.isNotEmpty()) { return true }
        val firstFormalType = fnType.valueFormals.firstOrNull()?.staticType ?: return true
        return typeContext.isSubType(receiverType, firstFormalType)
    }

    private fun typeForExtensionResolution(
        pos: Position,
        extensionResolution: ExtensionResolution,
    ): StaticType? {
        val document = ti.typerPlan.root.document
        val extensionRef = extensionResolution.toLeaf(document, pos)
        typeSubTree(extensionRef)
        return ti.decisionType(extensionRef)
    }

    private fun typeForComma(t: CallTree): TypedVariants {
        // It's variadic, but we can't use a variadic signature since its function
        // depends on the last argument, but not any of the preceding.
        // We want context to propagate through it to any generic function calls in
        // the last position, so we generate a function type like
        //    fn <T>(AnyValue, AnyValue, T): T
        // where AnyValue occurs one less time than the number of arguments.
        val arity = t.size - 1
        if (arity == 0) {
            return TypedVariants(listOf(InvalidType), listOf(becauseArityMismatch(t.pos, 1)))
        }
        val typeT = MkType.nominal(commaT)
        return TypedVariants(
            listOf(
                MkType.fnDetails(
                    typeFormals = listOf(commaT),
                    valueFormals = buildList {
                        repeat(arity - 1) {
                            add(FunctionType.ValueFormal(null, anyValueType, isOptional = false))
                        }
                        add(FunctionType.ValueFormal(null, typeT, isOptional = false))
                    },
                    returnType = typeT,
                ),
            ),
            listOf(),
        )
    }

    companion object {
        /** Type formal for the comma function. */
        private val commaT = TypeFormal(
            pos = Position(CoreCodeLocation, 0, 0),
            name = BuiltinName("comma.T"),
            symbol = Symbol("T"),
            variance = Variance.Invariant,
            mutationCount = AtomicCounter(),
            upperBounds = listOf(anyValueType),
        )

        private fun assignmentDecision(leftType: Type2) = Decision(
            leftType,
            variant = Signature2(
                returnType2 = leftType,
                hasThisFormal = false,
                requiredInputTypes = listOf(leftType, leftType),
            ),
        )
    }

    private class LateTypedCall(
        /**
         * An edge whose source is the call that nests the late-typed call, and whose target
         * is an ancestor (non-strict) of [callTree].
         */
        val nestingCall: TEdge?,
        /** A call that does not nest directly, but is an argument by reference. */
        val aliasedCall: TyperPlan.AliasedCall?,
        /** The inputs to the call. */
        val inputTrees: List<Tree>,
        /**
         * The inferred types of the inputs or the inference variable that should bind to that type
         * when the call is eventually typed in the context of other calls that can supply that info.
         */
        val inputBounds: List<InputBound>,
        val outputBounds: List<OutputBound>,
        val hasTrailingBlock: Boolean,
        val contextType: Type2?,
        /**
         * An inference variable, if any, that must bind to the same type as the call's passing type.
         * This allows calls which use this call's result as an input to include this inference
         * variable in their [inputBounds] list.
         */
        val passVar: TypeVar,
        /** The calleeType pruned of any incompatible variants. */
        val calleeVariants: List<Callee>,
        /** Types and positions of explicitly provided type parameters for this call. */
        val explicitActualTypesAndPositions: List<Pair<StaticType, Position>>?,
    ) {
        val callTree: CallTree
            get() = aliasedCall?.aliased ?: (nestingCall!!.target as CallTree)
    }
}

private const val AS_ARITY = 3 // Callee, value to test, goal type

private const val GETP_ARITY = 2 // (rightName, this)
private const val GETS_ARITY = 2 // (type, memberName)

private fun typeBindingMapper(basis: NominalType): ((StaticType) -> StaticType)? {
    val formals = basis.definition.formals
    val actuals = basis.bindings
    if (formals.size != actuals.size) { return null }

    if (actuals.isEmpty()) { return { it } }

    val formalToActual =
        (formals zip actuals).associate { it.first.name to it.second }
    val mapper = TypeBindingMapper(formalToActual)
    return { t -> MkType.map(t, mapper) }
}

private val Tree.isDirectlyNestedCallParameter: Boolean
    get() {
        val edge = this.incoming
        val parent = edge?.source
        return parent is CallTree &&
            edge != parent.edgeOrNull(0) && // Is not the callee
            !isAssignment(parent)
    }

/**
 * Make debug trace less spammy by avoiding trace lines for things that
 * have super-predictable types.
 */
private val Tree.typingIsSpammyInLogs: Boolean get() = when (this) {
    is StayLeaf, is DeclTree, is LeftNameLeaf -> true
    is ValueLeaf -> {
        val parent = incoming?.source
        // Don't log every piece of declaration or function metadata
        parent is DeclTree || parent is FunTree
    }
    else -> false
}

private enum class LateType2CheckResult {
    /** We need to inter-twine the call with the call it nests in */
    TypeLater,

    /**
     * Use the context type, but do not wait until later to type the call.
     *
     * To understand the difference between this and [Immediate], consider:
     *
     * ```temper
     * let f<T>(...els: List<T>): Foo<T> { ... }
     *
     * // This call requires the context type since the type <T> does not appear in the type of any
     * // actual input, but does appear in the return type.
     * let x: Foo<String> = f();
     *
     * // This call is self-sufficient.  Its actual argument's type mentions <T> so there are no type
     * // parameters to f that cannot be bound based on inference to arguments; we need not take into
     * // account return context
     * let y: Foo<String> = f("foo");
     * ```
     *
     * Not using return context when we don't need it makes typing more consistent across code
     * re-organizations.
     */
    UseContextType,

    /** Type the call now */
    Immediate,
}

private fun TypeContext2.valueFormalTypeAt(variants: Iterable<Callee>, index: Int, typeActuals: List<Type2>?): Type2? {
    val ts = buildList {
        for (variant in variants) {
            val sig = variant.sig
            if (typeActuals != null && typeActuals.size > sig.typeFormals.size) {
                continue
            }

            var argType = sig.valueFormalForActual(index)?.type
                ?: continue // arity mismatch so ignore this variant

            // Next, if we can bind arguments, great do that.
            if (sig.typeFormals.isNotEmpty() && typeActuals != null) {
                val bindings = buildMap {
                    for (i in 0 until min(sig.typeFormals.size, typeActuals.size)) {
                        this@buildMap[sig.typeFormals[i]] = typeActuals[i]
                    }
                }
                argType = argType.mapType(bindings)
            }

            // Finally, we have to reject if argType uses typeFormals from sig.
            // Otherwise, we risk leaking type formals out of their scope.
            if (sig.typeFormals.isNotEmpty()) {
                val typeFormalSet = sig.typeFormals.toSet()
                if (argType.mentions { it in typeFormalSet }) {
                    // We can't meaningfully later compare types in the absence of enough
                    // binding info.
                    return@valueFormalTypeAt null
                }
            }

            add(argType)
        }
    }
    return if (ts.isNotEmpty()) {
        var glb: Type2? = null
        for (t in ts) {
            glb = if (glb == null) {
                t
            } else {
                this.glb(glb, t) ?: return null
            }
        }
        glb
    } else {
        null
    }
}

private fun StaticType.returnType(): StaticType? = when (this) {
    is AndType -> MkType.and(members.mapNotNull { it.returnType() })
    is OrType -> MkType.or(members.mapNotNull { it.returnType() })
    is FunctionType -> returnType
    else -> null
}

private enum class MemberUsage2 {
    /** Usable member. */
    Good,

    /** Wrong usage, such as getter or setter. */
    Incompatible,

    /** Hidden, such as for being private. */
    Invisible,

    /** Both incompatible and invisible. Could use bits or enum sets, but for now the combos are simple. */
    IncompatibleAndInvisible,
}

/**
 * For example, merging [from] `Fuji<Int>?` [into] `Apple throws Bubble`, return `Apple<Int> throws Bubble`.
 * Results are undefined for more than one [NominalType] on either side.
 */
private fun mergeTypeArgs(from: StaticType?, into: StaticType): StaticType {
    fun findNominal(type: StaticType?): NominalType? {
        return when (type) {
            is NominalType -> when {
                type.definition === WellKnownTypes.nullTypeDefinition -> null
                else -> type
            }
            is OrType -> type.members.firstNotNullOfOrNull { findNominal(it) }
            else -> null
        }
    }
    val fromNominal = findNominal(from) ?: return into
    fromNominal.isUnbound() && return into // nothing to work with
    val intoNominal = findNominal(into) ?: return into
    val fromSupers = SuperTypeTree.of(fromNominal)
    val mergedNominals = fromSupers.byDefinition[intoNominal.definition] ?: run reverse@{
        // Down-casting is more complicated without subtype tree. Propagate abstract bindings then map back to actuals.
        val intoFormalBindings = intoNominal.definition.formals.map { MkType.nominal(it) }
        val intoFormalBound = MkType.nominal(intoNominal.definition, intoFormalBindings)
        val fromFormalBounds = SuperTypeTree.of(intoFormalBound).byDefinition[fromNominal.definition]
        fromFormalBounds?.size == 1 || return@reverse null
        val fromFormalBindings = fromFormalBounds.first().bindings
        // Make sure they all map. Don't bother with sets because presumed few.
        fromFormalBindings.all { it in intoFormalBindings } || return@reverse null
        // Then grab them by index from the `from` actuals.
        val mergedBindings = intoFormalBindings.map { fromNominal.bindings[fromFormalBindings.indexOf(it)] }
        listOf(MkType.nominal(intoNominal.definition, mergedBindings))
    } ?: return into
    mergedNominals.size == 1 || return into
    fun insert(type: StaticType): StaticType {
        return when {
            type === intoNominal -> mergedNominals.first()
            type is OrType -> MkType.or(type.members.map { insert(it) }.toSet())
            else -> type
        }
    }
    return insert(into)
}

/** For example, `Apple?` returns true if the class is generic, as in `Apple<T>`. */
private fun StaticType.hasUnbound(): Boolean {
    return when (this) {
        is NominalType -> isUnbound()
        is OrType -> members.any { it.hasUnbound() }
        else -> false
    }
}

/**
 * Pulls out the function type parts of a complex callee type.
 *
 * Specifically, if the type is an intersection of function types and maybe marker interfaces,
 * returns an intersection of just the function types.
 *
 * For example, `MarkerInterface & fn (Arg): Ret` filters to `fn (Arg): Ret`.
 */
private fun coerceCalleeTypeToIntersectionOfFunctionTypes(
    calleeType: StaticType,
): StaticType = when (calleeType) {
    is AndType -> MkType.and(
        calleeType.members.map {
            coerceCalleeTypeToIntersectionOfFunctionTypes(it)
        },
    )
    is FunctionType -> calleeType
    InvalidType -> InvalidType
    // TODO: look through TypeFormal bounds and super-types for functional interface types
    is NominalType -> OrType.emptyOrType
    else -> OrType.emptyOrType
}

internal val Tree.isMetadataValue: Boolean get() {
    if (this !is ValueLeaf) { return false }

    val incoming = incoming
    return when (val parent = incoming?.source) {
        is DeclTree, is FunTree -> {
            val priorSibling = parent.childOrNull(incoming.edgeIndex - 1)
            priorSibling is ValueLeaf && priorSibling.content.typeTag == TSymbol
        }
        else -> false
    }
}

internal fun TypeContext.simpleOr(ts: Iterable<StaticType>): StaticType {
    var nullType: StaticType? = null
    var bubbleType: StaticType? = null

    // TODO: We may want to allow a type parameter whose upper bound
    // is null or bubble as free-standing in a union.
    // That change should be accompanied by changes to the *TmpL.UnionType*
    // representation to allow for isolating conditional nulls in a union type.

    val ubs = mutableListOf<StaticType>()
    for (t in ts) {
        if (nullType == null && t is NominalType && t.definition == WellKnownTypes.nullTypeDefinition) {
            nullType = t
        } else if (bubbleType == null && t is BubbleType) {
            bubbleType = t
        } else {
            ubs.add(t)
        }
    }
    if (ubs.size <= 1) {
        return MkType.or(ts)
    }

    var ub = ubs.first()
    for (i in 1 until ubs.size) {
        ub = lub(ub, ubs[i], simplify = true)
    }

    return MkType.or(listOfNotNull(ub, nullType, bubbleType))
}

@OptIn(ExperimentalContracts::class)
internal fun isNullValueLeaf(t: Tree): Boolean {
    contract {
        returns(true) implies (t is ValueLeaf)
    }
    return t is ValueLeaf && t.content == TNull.value
}

internal fun invalidBecauseMissingType(p: Positioned, subject: String): Pair<TypeReason, InvalidType> =
    TypeReason(
        LogEntry(
            Log.Error,
            MessageTemplate.MissingType,
            p.pos,
            listOf(subject),
        ),
    ) to InvalidType

internal fun invalid2BecauseMissingType(p: Positioned, subject: String): Pair<TypeReason, DefinedNonNullType> =
    invalidBecauseMissingType(p, subject).first to invalidType2

internal fun LogSink.logInvalidBecauseMissingType(p: Positioned, subject: String): InvalidType {
    val (r, t) = invalidBecauseMissingType(p, subject)
    r.logTo(this)
    return t
}

internal fun LogSink.logInvalid2BecauseMissingType(p: Positioned, subject: String): DefinedNonNullType {
    val (r, t) = invalid2BecauseMissingType(p, subject)
    r.logTo(this)
    return t
}

internal val Tree.needsTypeInfo get() = when (this) {
    is NoTypeInferencesTree -> false
    is BlockTree -> false
    is CallTree -> true
    is DeclTree -> false
    is FunTree -> true
    is NameLeaf -> true
    is ValueLeaf -> true
}

private val StaticType.fnTypesIterable: Iterable<FunctionType> get() {
    if (this is FunctionType) {
        return listOf(this)
    }
    if (this is AndType) {
        return members.flatMap {
            it.fnTypesIterable
        }
    }
    return listOf()
}

private fun MutableCollection<Callee>.explodeCalleeType(
    t: StaticType,
    priority: CalleePriority,
    specialize: (Signature2) -> Signature2,
) {
    when (t) {
        is FunctionType -> add(Callee(t, priority))
        is NominalType -> {
            if (functionalInterfaceSymbol in t.definition.metadata) {
                withType(
                    hackMapOldStyleToNew(t),
                    fn = { _, sig, _ ->
                        add(Callee(specialize(sig), priority))
                    },
                    fallback = {},
                )
            }
        }
        is AndType ->
            for (mt in t.members) {
                explodeCalleeType(mt, priority, specialize)
            }
        OrType.emptyOrType -> {}
        is OrType -> explodeCalleeType(excludeNullAndBubble(t), priority, specialize)
        else -> {} // TODO: add a problem?
    }
}

internal fun isCallable(t: StaticType): Boolean = when (t) {
    is AndType -> t.members.any { isCallable(it) }
    InvalidType -> false
    is OrType -> t.members.all { isCallable(it) || it is BubbleType }
    BubbleType -> false
    is FunctionType -> true
    is NominalType -> withType(
        hackMapOldStyleToNew(t),
        fallback = { false },
        fn = { _, _, _ -> true },
    )
    TopType -> false
}

/** We allow auto-generated assignments of exactly `void` to `Never<Void>` return types. */
fun isAllowedVoidAssignment(leftType: Type2?, right: Tree) =
    leftType in allowedVoidReceiversHacky && right.valueContained == void

private val allowedVoidReceiversHacky = setOf(
    voidType2,
    MkType2(WellKnownTypes.neverTypeDefinition).actuals(listOf(voidType2)).get(),
    // HACK: disallow this once new<->old never-type compatibility ironed out
    MkType2(WellKnownTypes.neverTypeDefinition).get(),
)

private fun fnByName(callee: Tree?, env: Environment): MacroValue? {
    val builtinName = (callee as? RightNameLeaf)?.content as? BuiltinName
        ?: return null
    val result = env[builtinName, InterpreterCallback.NullInterpreterCallback]
    return (result as? Value<*>)?.let { TFunction.unpackOrNull(it) }
}
