#compdef fuzzyctl
# Zsh completion for fuzzyctl.
# Install as _fuzzyctl in a directory on $fpath.

_fuzzyctl() {
    _arguments -s \
        '(-h --help)'{-h,--help}'[Print help]' \
        '(-V --version)'{-V,--version}'[Print version]' \
        '--root[Directory tree to walk]:directory:_directories' \
        '--limit[Maximum number of matches]:count:(5 10 15 25 50)' \
        '--preview-lines[Lines shown in the preview]:count:(8 12 20 30)' \
        '--no-preview[Do not render a preview]' \
        '*:query:_files'
}

_fuzzyctl "$@"
