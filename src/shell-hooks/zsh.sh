# BEGIN shell-logger hook
_shell_logger_preexec() {{
    _SHELL_LOGGER_CMD="$1"
}}

_shell_logger_precmd() {{
    local exit_code=$?
    if [[ -n "$_SHELL_LOGGER_CMD" ]]; then
        shlog log --cmd "$_SHELL_LOGGER_CMD" --cwd "$PWD" --exit "$exit_code" --host "$(hostname)" --shell "zsh"
        unset _SHELL_LOGGER_CMD
    fi
}}

autoload -Uz add-zsh-hook
add-zsh-hook preexec _shell_logger_preexec
add-zsh-hook precmd _shell_logger_precmd
# END shell-logger hook
