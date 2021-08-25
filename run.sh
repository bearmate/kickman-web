export ROCKET_PROFILE="production"
export ROCKET_LOG_LEVEL="normal"

nohup ./bin/kicker-server > log.out 2> log.err < /dev/null &
