
# copy the asset folder into game
cp -r wasm/assets game

cd game

exec cargo run #--release

