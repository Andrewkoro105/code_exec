use crate::run_script::RunScript;

pub struct AnyhowRunner<T>(pub T);

impl<T, S, E> RunScript for AnyhowRunner<T>
where
    T: RunScript<Script = S, Error = E>,
    E: std::error::Error + Send + Sync + 'static,
{
    type Script = S;

    type Error = anyhow::Error;

    async fn run_script(
        &self,
        script: Self::Script,
        data: std::collections::HashMap<String, serde_json::Value>,
    ) -> Result<crate::values::Values, Self::Error> {
        Ok(self.0.run_script(script, data).await?)
    }
}
