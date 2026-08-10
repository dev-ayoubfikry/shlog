 # BEGIN shell-logger hook
 _shell_logger_precmd() {{
     local exit_code=$?
     local cmd=$(history 1 | sed 's/^[ ]*[0-9]\+[ ]*//')
     if [[ -n "$cmd" && "$cmd" != "$_SHELL_LOGGER_LAST_CMD" ]]; then
         shlog log --cmd "$cmd" --cwd "$PWD" --exit "$exit_code" --host "$(hostname)" --shell "bash"
         _SHELL_LOGGER_LAST_CMD="$cmd"
     fi
 }}
 PROMPT_COMMAND="_shell_logger_precmd;${{PROMPT_COMMAND}}"
 # END shell-logger hook
