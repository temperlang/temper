//! Services (RFC 674): `import(I)`, which settling makes `linkService(I)`,
//! calls the provider of the interface `I` that the environment has, and
//! gives what it makes; `provideService(I, provider)` sets that provider,
//! a `Supplier<I>`, as `provideService(Random) { new SystemRandom() }`.
//! What's kept is the provider, not a value, so each import may get an
//! implementation of its own, as a test's fresh seeded one. Backends key
//! implementations by `I`'s qname, so `I` must be an interface without
//! type parameters: a class has no implementations to choose among, and
//! `I<A>`'s type argument couldn't be part of the key.

use crate::builtins::{Function, TYPES};
use crate::core::CLASS_INTERFACE;
use crate::library::{Level, Message};
use crate::settle::Settle;
use crate::types::{TypeData, TypeId, UNKNOWN};
use temper_syntax::tree::NodeId;

use super::Site;

impl Settle {
    /// Checks `linkService(I)` or `provideService(I, provider)`, the call
    /// `call`: that `I` is an interface without type parameters, noting it
    /// for tmpl, and that `provider` is a `Supplier<I>`.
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
        if let (Function::ProvideService, [_, provider]) = (f, args) {
            let wanted = self.provider_type(t);
            self.check_value(wanted, *provider, Site::Arg);
        }
    }

    /// `Supplier<I>`, what provides the interface `I`'s type `t`, so that
    /// `provideService(I) { new C() }`'s block is typed as one; unknown
    /// where `t` is.
    pub(super) fn provider_type(&mut self, t: TypeId) -> TypeId {
        let supplier = TYPES.iter().position(|&n| n == "Supplier");
        match supplier {
            Some(i) if self.typing.types.is_known(t) => {
                let base = self.typing.types.builtin(i as u8);
                (self.typing.types).intern(TypeData::Applied {
                    base,
                    args: vec![t],
                })
            }
            _ => UNKNOWN,
        }
    }
}
