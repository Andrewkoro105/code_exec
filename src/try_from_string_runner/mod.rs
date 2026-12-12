use crate::run_script::RunScript;

pub enum Error<E, TFE> {
    Script(E),
    FryFrom(TFE),
}

pub struct TryFromStringRunner<T>(pub T);

impl<T, S, E, TFE> RunScript for TryFromStringRunner<T>
where
    T: RunScript<Script = S, Error = E>,
    S: TryFrom<String, Error = TFE>,
{
    type Script = String;

    type Error = Error<E, TFE>;

    async fn run_script(
        &self,
        script: Self::Script,
        data: std::collections::HashMap<String, serde_json::Value>,
    ) -> Result<crate::values::Values, Self::Error> {
        self.0
            .run_script(script.try_into().map_err(Error::FryFrom)?, data)
            .await
            .map_err(Error::Script)
    }
}
