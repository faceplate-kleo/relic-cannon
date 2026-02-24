#!/bin/bash

# this is untested but it probably works :tm:

VERSION="16.4.1"
START=$(pwd)

mkdir -p localdata
cd localdata

wget "https://ddragon.leagueoflegends.com/cdn/dragontail-$VERSION.tgz" # 2.5ish GB watch it
tar -xpf "./dragontail-$VERSION.tgz"
# rm "./dragontail-$VERSION.tgz"

cat "./localdata/$VERSION/data/en_US/champion/Senna.json" | jq > ./_senna_reference.json
cat "./localdata/$VERSION/data/en_US/item.json" | jq > ./_item_reference.json
