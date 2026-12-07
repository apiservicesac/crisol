use syn::{FnArg, ImplItemFn, ReturnType, Type};

/// The checked signature of an `#[api]` method or an `#[override_of]` override.
pub(crate) struct MethodSignature {
    /// Parameter types in order: environment, records, arguments and, for overrides, next.
    pub parameter_types: Vec<Type>,
}

impl MethodSignature {
    const API_SIGNATURE: &'static str = "async fn name(environment: &mut Environment, \
        records: RecordSet, arguments: serde_json::Value) -> Result<serde_json::Value, OrmError>";

    const OVERRIDE_SIGNATURE: &'static str = "async fn name(environment: &mut Environment, \
        records: RecordSet, arguments: serde_json::Value, next: NextMethod) \
        -> Result<serde_json::Value, OrmError>";

    pub(crate) fn parse_api(function: &ImplItemFn) -> syn::Result<Self> {
        Self::parse(function, 3, Self::API_SIGNATURE)
    }

    pub(crate) fn parse_override(function: &ImplItemFn) -> syn::Result<Self> {
        Self::parse(function, 4, Self::OVERRIDE_SIGNATURE)
    }

    fn parse(
        function: &ImplItemFn,
        expected_count: usize,
        expected_signature: &str,
    ) -> syn::Result<Self> {
        let signature = &function.sig;
        let mismatch = |spanned: &dyn quote::ToTokens, problem: &str| {
            syn::Error::new_spanned(
                spanned,
                format!("{problem}; expected `{expected_signature}`"),
            )
        };
        if signature.asyncness.is_none() {
            return Err(mismatch(
                &signature.fn_token,
                "model methods must be `async`",
            ));
        }
        if !signature.generics.params.is_empty() {
            return Err(mismatch(
                &signature.generics,
                "model methods cannot be generic",
            ));
        }
        if matches!(signature.output, ReturnType::Default) {
            return Err(mismatch(
                &signature.ident,
                "model methods must return a `Result`",
            ));
        }
        if signature.inputs.len() != expected_count {
            return Err(mismatch(
                &signature.inputs,
                &format!(
                    "found {} parameters, this method needs {expected_count}",
                    signature.inputs.len()
                ),
            ));
        }
        let parameter_types = signature
            .inputs
            .iter()
            .map(|input| match input {
                FnArg::Typed(typed) => Ok((*typed.ty).clone()),
                FnArg::Receiver(receiver) => Err(mismatch(
                    receiver,
                    "model methods are associated functions without `self`",
                )),
            })
            .collect::<syn::Result<_>>()?;
        Ok(Self { parameter_types })
    }

    pub(crate) fn arguments_type(&self) -> &Type {
        &self.parameter_types[2]
    }
}
