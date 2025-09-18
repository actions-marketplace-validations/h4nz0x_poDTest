use ansi_term::Colour;

pub fn print_header(step: &str) {
    println!(
        "{}",
        Colour::Yellow.paint(format!(
            "######################################################\n#                                                    #\n#{:^50}#\n#                                                    #\n######################################################",
            step.to_uppercase()
        ))
    );
}