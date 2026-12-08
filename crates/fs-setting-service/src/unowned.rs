//! The form source while the owner is unknown: it answers, and refuses everything with the reason.
//!
//! Pattern: Null Object that fails closed - no store behind it; a write answers in its `problem` as the contract says, a
//! read fails with the same problem.

use std::rc::Rc;

use fs_interfaces::formsource_capnp::form_source;
use fs_rpc::Problem;
use fs_settings_rpc::OWNER_UNKNOWN;

/// Serves no record and changes nothing.
pub(crate) struct Unowned;

fn why() -> Problem {
    Problem::new("form-source-forbidden", OWNER_UNKNOWN, OWNER_UNKNOWN, 403)
}

macro_rules! refuse_write {
    ($results:expr) => {{
        let mut out = $results.get();
        out.set_failed(true);
        why().write(out.init_problem());
        Ok(())
    }};
}

#[allow(clippy::unused_async_trait_impl)] // the generated server trait is async
impl form_source::Server for Unowned {
    async fn hello(
        self: Rc<Self>,
        _: form_source::HelloParams,
        _: form_source::HelloResults,
    ) -> Result<(), capnp::Error> {
        Err(why().into_error())
    }

    async fn page(
        self: Rc<Self>,
        _: form_source::PageParams,
        _: form_source::PageResults,
    ) -> Result<(), capnp::Error> {
        Err(why().into_error())
    }

    async fn invoke(
        self: Rc<Self>,
        _: form_source::InvokeParams,
        mut results: form_source::InvokeResults,
    ) -> Result<(), capnp::Error> {
        refuse_write!(results)
    }

    async fn invoke_if(
        self: Rc<Self>,
        _: form_source::InvokeIfParams,
        mut results: form_source::InvokeIfResults,
    ) -> Result<(), capnp::Error> {
        refuse_write!(results)
    }

    async fn revert(
        self: Rc<Self>,
        _: form_source::RevertParams,
        mut results: form_source::RevertResults,
    ) -> Result<(), capnp::Error> {
        refuse_write!(results)
    }

    async fn invoke_by(
        self: Rc<Self>,
        _: form_source::InvokeByParams,
        mut results: form_source::InvokeByResults,
    ) -> Result<(), capnp::Error> {
        refuse_write!(results)
    }
}
