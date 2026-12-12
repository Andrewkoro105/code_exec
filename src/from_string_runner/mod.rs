use crate::run_script::RunScript;

pub struct FromStringRunner<T>(pub T);

impl<T, S, E> RunScript for FromStringRunner<T>
where
    T: RunScript<Script = S, Error = E>,
    S: From<String>,
{
    type Script = String;

    type Error = E;

    async fn run_script(
        &self,
        script: Self::Script,
        data: std::collections::HashMap<String, serde_json::Value>,
    ) -> Result<crate::values::Values, Self::Error> {
        self.0.run_script(script.into(), data).await
    }
}
