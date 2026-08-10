pub fn execute(shell: String) {
    let script = match shell.as_str() {
        "zsh" => include_str!("../shell-hooks/zsh.sh"),
        "bash" => include_str!("../shell-hooks/bash.sh"),
        _ => {
            eprintln!("Unsupported shell. Use 'zsh' or 'bash'.");
            return;
        }
    };

    // Print the embedded script
    print!("{}", script);
}
