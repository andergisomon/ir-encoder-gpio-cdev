alias s := send
alias b := build
alias bs := buildsend

send:
    rsync -avz -e "ssh -i ~/gipop_plc" /Users/ander/Documents/proj/ir-encoder-gpio-cdev/target/aarch64-unknown-linux-gnu/release/examples/irencoder_example  pi@raspberrypi.local:/home/pi/palanuk/anc

build:
    cargo zigbuild --example irencoder_example --target aarch64-unknown-linux-gnu --release

buildsend:
    cargo zigbuild --example irencoder_example --target aarch64-unknown-linux-gnu --release
    rsync -avz -e "ssh -i ~/gipop_plc" /Users/ander/Documents/proj/ir-encoder-gpio-cdev/target/aarch64-unknown-linux-gnu/release/examples/irencoder_example  pi@raspberrypi.local:/home/pi/palanuk/anc
