//! A feature for standardizing script execution across different systems.
use crate::{run_script::RunScript, values::Values};
use serde_json::Value as JsonValue;
use std::{collections::HashMap, pin::Pin};

/// A feature for standardizing script execution across different systems.
pub trait BoxedRunScript {
    type Script;
    type Error;

    ///  Runs a script in an isolated environment
    /// # Arguments
    /// - `script` — the script to run
    /// - `data` — parameters passed to the script
    fn boxed_run_script(
        &self,
        script: Self::Script,
        data: HashMap<String, JsonValue>,
    ) -> Pin<Box<dyn Future<Output = Result<Values, Self::Error>> + '_>>;
}

impl<T, S, E> BoxedRunScript for T
where
    T: RunScript<Script = S, Error = E>,
{
    type Script = S;

    type Error = E;

    fn boxed_run_script(
        &self,
        script: Self::Script,
        data: HashMap<String, JsonValue>,
    ) -> Pin<Box<dyn Future<Output = Result<Values, Self::Error>> + '_>> {
        Box::pin(self.run_script(script, data))
    }
}
