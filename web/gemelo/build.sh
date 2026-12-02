npx esbuild src/main.js --bundle --format=esm --minify --loader:.bin=binary --loader:.webp=dataurl --outfile=dist/scene.js
