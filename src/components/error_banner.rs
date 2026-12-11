use implicit_clone::unsync::IString;
use yew::prelude::*;

/// Shows an error to the player and logs it. Cheap to clone and always
/// equal to itself, so providing it never re-renders consumers.
#[derive(Clone, PartialEq)]
pub struct ErrorReporter(Option<UseStateSetter<Option<IString>>>);

impl ErrorReporter {
    pub fn new(setter: UseStateSetter<Option<IString>>) -> Self {
        Self(Some(setter))
    }

    pub fn report(&self, message: impl Into<IString>) {
        let message = message.into();
        log::error!("{message}");
        if let Some(setter) = &self.0 {
            setter.set(Some(message));
        }
    }
}

/// Reporter for the nearest `<ContextProvider<ErrorReporter>>`. Outside one,
/// errors are only logged.
#[hook]
pub fn use_error_reporter() -> ErrorReporter {
    use_context::<ErrorReporter>().unwrap_or(ErrorReporter(None))
}

#[derive(Properties, PartialEq)]
pub struct ErrorBannerProps {
    pub message: IString,
    pub on_dismiss: Callback<()>,
}

#[function_component(ErrorBanner)]
pub fn error_banner(props: &ErrorBannerProps) -> Html {
    let onclick = props.on_dismiss.reform(|_: MouseEvent| ());
    html! {
        <div class="error-banner" role="alert">
            <span>{ &props.message }</span>
            <button type="button" aria-label="Dismiss" {onclick}>{ "×" }</button>
        </div>
    }
}
