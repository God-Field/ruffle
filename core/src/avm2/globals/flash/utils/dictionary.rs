use crate::avm2::Error;
use crate::avm2::activation::Activation;
use crate::avm2::function::FunctionArgs;
use crate::avm2::parameters::ParametersExt;
use crate::avm2::value::Value;

pub use crate::avm2::object::dictionary_allocator;

pub fn init<'gc>(
    activation: &mut Activation<'_, 'gc>,
    this: Value<'gc>,
    args: FunctionArgs<'_, 'gc>,
) -> Result<Value<'gc>, Error<'gc>> {
    this.as_object()
        .unwrap()
        .as_dictionary_object()
        .unwrap()
        .init(activation.gc(), args.get_bool(0));
    Ok(Value::Undefined)
}
