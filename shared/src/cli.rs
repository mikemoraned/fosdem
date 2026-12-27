use indicatif::{ProgressBar, ProgressState, ProgressStyle};
use std::fmt::Write;

pub fn progress_bar(total_size: u64) -> ProgressBar {
    use indicatif::HumanDuration;

    #[expect(clippy::unwrap_used, reason = "the template is a valid constant")]
    let style = ProgressStyle::with_template(
        "{spinner:.green} [{elapsed_precise}] [{wide_bar:.cyan/blue}] {pos:>5}/{len:5} ({eta})",
    )
    .unwrap();
    let bar = ProgressBar::new(total_size);
    bar.set_style(
        style.with_key("eta", |state: &ProgressState, w: &mut dyn Write| {
            #[expect(
                clippy::unwrap_used,
                reason = "indicatif renders into a String, so writing cannot fail"
            )]
            write!(w, "{}", HumanDuration(state.eta())).unwrap();
        }),
    );
    bar
}
