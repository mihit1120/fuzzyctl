# Bash completion for fuzzyctl.
# Install with: source contrib/completions/fuzzyctl.bash

_fuzzyctl() {
    local cur prev opts
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"

    opts="-h --help -V --version --root --limit --preview-lines --no-preview"

    case "${prev}" in
        --root)
            COMPREPLY=( $(compgen -d -- "${cur}") )
            return 0
            ;;
        --limit|--preview-lines)
            COMPREPLY=( $(compgen -W "5 10 15 25 50" -- "${cur}") )
            return 0
            ;;
    esac

    if [[ "${cur}" == -* ]]; then
        COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
    else
        # Complete file paths relative to the search root.
        COMPREPLY=( $(compgen -f -- "${cur}") )
    fi
    return 0
}

complete -F _fuzzyctl fuzzyctl
