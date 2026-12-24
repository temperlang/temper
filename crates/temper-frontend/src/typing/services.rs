//! Services (RFC 674): `import(I)`, which settling makes `linkService(I)`,
//! links to the implementation of the interface `I` that the environment
//! provides, and `provideService(I, impl)` provides one. Backends key
//! implementations by `I`'s qname, so `I` must be an interface without
//! type parameters: a class has no implementations to choose among, and
//! `I<A>`'s type argument couldn't be part of the key.

use crate::builtins::Function;
use crate::core::CLASS_INTERFACE;
use crate::library::{Level, Message};
use crate::settle::Settle;
use crate::types::TypeData;
use temper_syntax::tree::NodeId;

use super::Site;

impl Settle {
    /// Checks `linkService(I)` or `provideService(I, impl)`, the call
    /// `call`: that `I` is an interface without type parameters, noting it
    /// for tmpl, and that `impl` is an `I`.
    pub(super) fn check_service(&mut self, call: NodeId, f: Function, args: &[NodeId]) {
        let Some(&ty) = args.first() else { return };
        let t = self.eval_type(ty);
        let interface = match *self.typing.types.get(t) {
            TypeData::Class(symbol) => self
                .type_decl(symbol)
                .filter(|&d| self.lib.tree.data(d) & CLASS_INTERFACE != 0)
                .map(|_| symbol),
            _ => None,
        };
        match interface {
            Some(symbol) => {
                self.typing.service_targets.insert(call, symbol);
            }
            None if self.typing.types.is_known(t) => {
                let message = Message::NotAService(self.show(t));
                let span = self.lib.tree.span(ty);
                self.lib.report(Level::Error, message, span);
            }
            None => {}
        }
        if let (Function::ProvideService, [_, implementation]) = (f, args) {
            self.check_value(t, *implementation, Site::Arg);
        }
    }
}
