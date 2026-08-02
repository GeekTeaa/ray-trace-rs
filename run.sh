#!/bin/bash

cargo run >./image.ppm

feh --title "float_feh" ./image.ppm &
sleep 0.1 && i3-msg '[title="float_feh"] floating enable'
