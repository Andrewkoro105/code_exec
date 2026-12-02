use crate::{run_script::RunScript, values::Values};
use rhai::EvalAltResult;
use sugar::hashmap;

#[derive(Default)]
pub struct RhaiRunner {}

impl RunScript for RhaiRunner {
    type Script = String;

    type Error = Box<EvalAltResult>;

    async fn run_script(
        &self,
        script: Self::Script,
        data: std::collections::HashMap<String, serde_json::Value>,
    ) -> Result<Values, Self::Error> {
        let engine = rhai::Engine::new();
        let result: serde_json::Value = rhai::serde::from_dynamic(&engine.eval_with_scope(
            &mut rhai::Scope::from_iter([(
                "input_data".to_owned(),
                rhai::serde::to_dynamic(data)?,
            )]),
            &script,
        )?)?;
        let result_name = format!("{}_rhai_result", env!("CARGO_PKG_NAME"));
        Ok(Values::new(
            hashmap! {
                result_name.clone() => result,
            },
            result_name,
        ))
    }
}

#[cfg(test)]
mod test {
    use crate::{rhai_runner::RhaiRunner, run_script::RunScript};
    use serde_json::{Number, Value};
    use sugar::hashmap;

    #[tokio::test]
    async fn run_script_test() {
        let runner = RhaiRunner::default();

        let result = runner
            .run_script(
                "input_data.a + input_data.b * input_data.b".to_string(),
                hashmap! {
                    "a".to_owned() => Value::Number(Number::from_u128(34).unwrap()),
                    "b".to_owned() => Value::Number(Number::from_u128(42).unwrap()),
                },
            )
            .await
            .unwrap()
            .get_result()
            .as_i64()
            .unwrap();

        assert_eq!(result, 34 + 42 * 42);
    }
}
