//! Function values in C++, as Kotlin's C++ backend writes them: a
//! function type, or a `@fun` interface, is a `std::function`, a
//! parameter of one a `const &`; a literal is a lambda that captures by
//! value, `[=](int32_t x) -> int32_t { return f(f(x)); }`, or with more
//! statements, an `auto` local declared before the statement it's in; a
//! reference to a function names it; and a call of a value calls it.
//!
//! Safer than Kotlin's, which captures a local the lambda assigns by
//! reference (`[=, &count]`), so a closure that outlives its function
//! writes a dead stack slot: a local that a lambda captures and that's
//! assigned is a cell, a `std::shared_ptr` the lambda copies, read as
//! `*count` and written as `*count = …`. And `this` in a lambda is the
//! member's `self`, a `shared_ptr` the lambda copies, never the raw
//! pointer.

use super::*;
use temper_tmpl::Kids;
use temper_tmpl::analysis::walk;

impl Translator<'_> {
    /// A `std::function` from a signature: `std::function<int32_t(int32_t)>`.
    pub(crate) fn function_type(&self, ty: TypeId) -> R<String> {
        self.named_function_type(ty, &[])
    }

    /// [`Self::function_type`], with its parameters named `names`, where
    /// there's a name for each and each is a C++ name that names nothing
    /// else in the type, as a `@fun` alias names its `apply`'s:
    /// `std::function<bool(int32_t x)>`. A keyword or macro's name takes
    /// `_` after it, as [`names::RULES`] escapes it.
    pub(crate) fn named_function_type(&self, ty: TypeId, names: &[String]) -> R<String> {
        let Some(sig) = temper_tmpl::analysis::fun_signature(self.p, ty) else {
            return not_yet("a std::function for another type");
        };
        let Some(s) = self.p.types.signature(sig) else {
            return not_yet("a function type without a signature");
        };
        if s.optional.contains(&true) {
            return not_yet("a function type with optional parameters");
        }
        let mut texts = Vec::new();
        for &t in s.params {
            texts.push(self.ty(t)?);
        }
        let result = self.ty(s.result)?;
        if let Some(names) = cpp_param_names(names, &texts, &result) {
            for (text, name) in texts.iter_mut().zip(names) {
                text.push(' ');
                text.push_str(&name);
            }
        }
        Ok(format!("std::function<{result}({})>", texts.join(", ")))
    }

    /// Whether a local is a cell: captured by a lambda and assigned.
    pub(crate) fn is_cell(&self, decl: DeclId) -> bool {
        self.whole.effects.cells.contains(&decl)
    }

    /// A function literal: a one-line lambda where its body is one
    /// statement but a loop, else an `auto` local of it declared before the
    /// statement it's in.
    pub(crate) fn literal(&mut self, decl: DeclId, params: Kids, body: NodeId) -> R<Expr> {
        let p = self.p;
        let mut captures = if p.decls.captures(decl).is_empty() && !uses_this(p, body) {
            String::new()
        } else {
            "=".to_string()
        };
        // In a group's method, what it uses of the group, copied.
        let group = self.group.clone();
        if let Some(g) = &group {
            if g.top {
                for &c in p.decls.captures(decl) {
                    if g.captures.contains(&c) {
                        let name = self.name(c);
                        captures.push_str(&format!(", {name} = {name}"));
                    }
                }
                if p.decls.captures(decl).iter().any(|c| g.members.contains(c)) {
                    captures.push_str(&format!(", {} = *this", g.var));
                }
                if let Some(field) = g.this_field.as_ref().filter(|_| uses_this(p, body)) {
                    captures.push_str(&format!(", {field} = {field}"));
                }
            }
            self.group.as_mut().unwrap().top = false;
        }
        let parts = self.literal_parts(decl, params, body);
        self.group = group;
        let (ps, result, stmts) = parts?;
        // A loop gets lines of its own, as a state machine's step's does.
        let one_line = match stmts.as_slice() {
            [] => true,
            [s] => !matches!(s, Stmt::While { .. } | Stmt::DoWhile { .. }),
            _ => false,
        };
        if one_line {
            return Ok(Expr::Lambda {
                captures,
                params: ps,
                result,
                body: stmts,
            });
        }
        // The naming pass gave it a name of its own in the function.
        let name = self.names.get(decl).to_string();
        self.pending.push(Stmt::LambdaLocal {
            name: name.clone(),
            captures,
            params: ps,
            result,
            body: stmts,
        });
        Ok(Expr::name(name))
    }

    /// A function literal's parameters (an unused one unnamed), result
    /// type, and body.
    #[allow(clippy::type_complexity)]
    pub(crate) fn literal_parts(
        &mut self,
        decl: DeclId,
        params: Kids,
        body: NodeId,
    ) -> R<(Vec<(String, String)>, String, Vec<Stmt>)> {
        let p = self.p;
        let Some(sig) = p.signature(decl) else {
            return not_yet("a function literal without a signature");
        };
        let result = self.ty(sig.result)?;
        // What the body reads; a parameter it doesn't is unnamed.
        let mut used = std::collections::HashSet::new();
        walk(p, body, &mut |id| {
            if let Node::Local { local } = p.nodes.get(id) {
                used.insert(local);
            }
        });
        let mut ps = Vec::new();
        for &param in p.nodes.list(params) {
            if let Node::Param { decl } = p.nodes.get(param) {
                let name = match used.contains(&decl) {
                    true => self.name(decl),
                    false => String::new(),
                };
                ps.push((self.ty(p.decls.get(decl).ty)?, name));
            }
        }
        // The function around it, whose state its own replaces.
        let saved = (
            std::mem::take(&mut self.loops),
            std::mem::take(&mut self.labels),
            std::mem::take(&mut self.pending),
            self.deferred,
            self.in_function,
        );
        self.deferred = 0;
        self.in_function = true;
        self.begin(&[body]);
        let stmts = self.stmts(body).map(reachable);
        let (loops, labels, pending, deferred, in_function) = saved;
        self.loops = loops;
        self.labels = labels;
        self.pending = pending;
        self.deferred = deferred;
        self.in_function = in_function;
        let mut stmts = stmts?;
        if sig.result == TypeId::VOID && stmts.last() == Some(&Stmt::Return(None)) {
            stmts.pop();
        }
        Ok((ps, result, stmts))
    }

    /// A declared function or static method by its name, which converts
    /// to a `std::function`: `addOne`, `Scaler::triple`, where Kotlin's
    /// names a static that isn't there.
    pub(crate) fn function_ref(&self, target: DeclId) -> R<Expr> {
        if !self.p.decls.type_params(target).is_empty() {
            return not_yet("a generic function as a value");
        }
        Ok(Expr::name(self.top_name(target)))
    }
}

/// Whether a literal's body uses `this`.
pub(crate) fn uses_this(p: &Program, body: NodeId) -> bool {
    let mut found = false;
    walk(p, body, &mut |id| {
        found |= matches!(p.nodes.get(id), Node::This {})
    });
    found
}

/// Parameters' names as C++ writes them in a function type whose
/// parameters' and result's types are `params` and `result`, escaped as
/// [`names::RULES`] escapes reserved names; `None` unless there's one
/// for each parameter, or where one isn't a C++ name, is reserved for
/// the implementation, is given twice, or is a name in the types, which
/// a parameter's name would hide from the parameters after it.
fn cpp_param_names(names: &[String], params: &[String], result: &str) -> Option<Vec<String>> {
    if names.len() != params.len() || names.is_empty() {
        return None;
    }
    let in_types: HashSet<&str> = (params.iter().map(String::as_str).chain([result]))
        .flat_map(|t| t.split(|c: char| !(c == '_' || c.is_alphanumeric())))
        .collect();
    let mut out: Vec<String> = Vec::new();
    for name in names {
        let mut chars = name.chars();
        let first = chars.next()?;
        if !(names::RULES.identifier)(first, true)
            || !chars.all(|c| (names::RULES.identifier)(c, false))
            || names::reserved_for_implementation(name)
        {
            return None;
        }
        let reserved = (names::RULES.reserved.iter()).any(|list| list.contains(&name.as_str()));
        let name = match reserved {
            true => format!("{name}_"),
            false => name.clone(),
        };
        if in_types.contains(name.as_str()) || out.contains(&name) {
            return None;
        }
        out.push(name);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::cpp_param_names;

    fn names(names: &[&str], params: &[&str]) -> Option<Vec<String>> {
        let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
        let params: Vec<String> = params.iter().map(|p| p.to_string()).collect();
        cpp_param_names(&names, &params, "bool")
    }

    /// A `@fun` alias's parameters keep their names where C++ can have
    /// them: a keyword or macro's escaped, and none where one would be
    /// reserved, given twice, or hide a type the others are written with.
    #[test]
    fn fun_alias_param_names() {
        let ok = |v: &[&str]| Some(v.iter().map(|n| n.to_string()).collect());
        assert_eq!(names(&["a", "b"], &["T", "T"]), ok(&["a", "b"]));
        assert_eq!(
            names(&["class", "NULL"], &["T", "T"]),
            ok(&["class_", "NULL_"])
        );
        assert_eq!(names(&["T", "b"], &["T", "T"]), None);
        assert_eq!(names(&["a", "a"], &["T", "T"]), None);
        assert_eq!(names(&["__a", "b"], &["T", "T"]), None);
        assert_eq!(names(&["a"], &["T", "T"]), None);
        assert_eq!(names(&["shared_ptr"], &["std::shared_ptr<P>"]), None);
        assert_eq!(names(&[], &[]), None);
    }
}
