#!/bin/sh
. /opt/muos/script/var/func.sh
SETUP_SDL_ENVIRONMENT 2>/dev/null || true

APP_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
mkdir -p "$APP_DIR/data"
cd "$APP_DIR" || exit 1

export HOME="$APP_DIR/data"
export XDG_DATA_HOME="$APP_DIR/data"
export XDG_CONFIG_HOME="$APP_DIR/data"
export XDG_CACHE_HOME="$APP_DIR/data/cache"
export RUST_LOG=info

PIDFILE=/tmp/ytm-rs.pid
HIDDEN=/tmp/ytm-rs.hidden
QUIT=/tmp/ytm-rs.quit

rm -f "$QUIT"

if [ -f "$PIDFILE" ] && kill -0 "$(cat "$PIDFILE")" 2>/dev/null; then
    rm -f "$HIDDEN"
    kill -USR1 "$(cat "$PIDFILE")"
    PID="$(cat "$PIDFILE")"
else
    rm -f "$HIDDEN"
    setsid ./ytm-rs > /tmp/ytm-rs.log 2>&1 < /dev/null &
    PID=$!
    echo "$PID" > "$PIDFILE"
fi

SET_VAR "system" "foreground_process" "ytm-rs"
while kill -0 "$PID" 2>/dev/null; do
    if [ -f "$HIDDEN" ]; then
        break
    fi
    sleep 0.2
done
exit 0
