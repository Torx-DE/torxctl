# torxctl

Command line control for the Torx compositor. It talks to the compositor
over a Unix socket.

    torxctl mode [name]            get or set the mode
    torxctl windows                list windows
    torxctl focus|close|minimize <id>
    torxctl launch <app>
    torxctl space <n>
    torxctl settings               open System Settings
    torxctl reload                 reload the config
    torxctl config                 print the effective config
    torxctl quit

Check out `torx-libs` next to this repo first.

## Build

    cargo build --release

GPL-3.0 licensed, see LICENSE.
