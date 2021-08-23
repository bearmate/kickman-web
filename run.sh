cargo build --release --package kicker-server --exclude kicker-manager

export ROCKET_PROFILE="production"
export ROCKET_ADDRESS="0.0.0.0"
export ROCKET_PORT=8008
export ROCKET_LOG_LEVEL="normal"

nohup cargo run --release --package kicker-server --exclude kicker-manager > log.out 2> log.err < /dev/null &
