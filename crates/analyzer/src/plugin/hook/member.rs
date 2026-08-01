//! Class-like member declaration hooks.
//!
//! The declaration hooks in `declaration.rs` fire for a class, interface, trait, enum or function,
//! but nothing fires for the members *inside* them. A rule that inspects method, property,
//! constant or enum-case declarations therefore has no position to attach to, even though the
//! analyzer already walks each member.
//!
//! These fire from the member loop in `analyze_class_like`, so they cover all four class-like kinds
//! in one place and carry the enclosing `ClassLikeMetadata`, which is what a member rule almost
//! always needs (is this a trait? what is the class named? does a parent declare this?).

use mago_codex::metadata::class_like::ClassLikeMetadata;
use mago_syntax::cst::ClassLikeConstant;
use mago_syntax::cst::EnumCase;
use mago_syntax::cst::Method;
use mago_syntax::cst::Property;

use crate::plugin::context::HookContext;
use crate::plugin::hook::HookResult;
use crate::plugin::provider::Provider;

/// Hook trait for intercepting class-like member declarations.
///
/// Every method has a default no-op body, so an implementation opts into only the member kinds it
/// cares about.
pub trait ClassLikeMemberHook: Provider {
    /// Called for each method declaration, before its body is analyzed.
    ///
    /// # Errors
    ///
    /// Returns [`HookError`] if the underlying plugin implementation propagates one.
    fn on_method(
        &self,
        _method: &Method<'_>,
        _class_like: &ClassLikeMetadata,
        _context: &mut HookContext<'_, '_>,
    ) -> HookResult<()> {
        Ok(())
    }

    /// Called for each property declaration.
    ///
    /// # Errors
    ///
    /// Returns [`HookError`] if the underlying plugin implementation propagates one.
    fn on_property(
        &self,
        _property: &Property<'_>,
        _class_like: &ClassLikeMetadata,
        _context: &mut HookContext<'_, '_>,
    ) -> HookResult<()> {
        Ok(())
    }

    /// Called for each class-like constant declaration.
    ///
    /// # Errors
    ///
    /// Returns [`HookError`] if the underlying plugin implementation propagates one.
    fn on_class_like_constant(
        &self,
        _constant: &ClassLikeConstant<'_>,
        _class_like: &ClassLikeMetadata,
        _context: &mut HookContext<'_, '_>,
    ) -> HookResult<()> {
        Ok(())
    }

    /// Called for each enum case declaration.
    ///
    /// # Errors
    ///
    /// Returns [`HookError`] if the underlying plugin implementation propagates one.
    fn on_enum_case(
        &self,
        _enum_case: &EnumCase<'_>,
        _class_like: &ClassLikeMetadata,
        _context: &mut HookContext<'_, '_>,
    ) -> HookResult<()> {
        Ok(())
    }
}
