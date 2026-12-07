import fs from 'node:fs';
import path from 'node:path';
import { defineConfig } from 'vite';

function copyWidgetCatalog() {
    return {
        name: 'lumex-copy-widget-catalog',
        closeBundle() {
            for (const file of ['widget-catalog.json', 'widget-catalog.js']) {
                const source = path.resolve('public', file);
                const target = path.resolve('dist-web', file);
                if (fs.existsSync(source)) fs.copyFileSync(source, target);
            }
        }
    };
}

function copyDevicePacks() {
    return {
        name: 'lumex-copy-device-packs',
        closeBundle() {
            const source = path.resolve('public/device-packs');
            const target = path.resolve('dist-web/device-packs');
            if (!fs.existsSync(source)) return;
            fs.mkdirSync(target, { recursive: true });
            for (const file of fs.readdirSync(source)) {
                if (file.endsWith('.json')) fs.copyFileSync(path.join(source, file), path.join(target, file));
            }
        }
    };
}

function copyMaterialFonts() {
    return {
        name: 'lumex-copy-material-fonts',
        closeBundle() {
            const source = path.resolve('public/fonts');
            const target = path.resolve('dist-web/fonts');
            if (!fs.existsSync(source)) return;
            fs.mkdirSync(target, { recursive: true });
            for (const file of fs.readdirSync(source)) {
                if (file.endsWith('.woff2')) fs.copyFileSync(path.join(source, file), path.join(target, file));
            }
        }
    };
}

function copyStaticDirectory(directory, name) {
    return {
        name: `lumex-copy-${name}`,
        closeBundle() {
            const source = path.resolve('public', directory);
            const target = path.resolve('dist-web', directory);
            if (!fs.existsSync(source)) return;
            fs.cpSync(source, target, { recursive: true, force: true });
        }
    };
}

function htmlComponents() {
    const publicRoot = path.resolve(process.cwd(), 'public');
    const partialsRoot = path.resolve(publicRoot, 'partials');
    const includePattern = () => /^[ \t]*<lumex-include src="([^"]+)"><\/lumex-include>[ \t]*\r?\n/gm;
    const expand = (html, stack = []) => html.replace(includePattern(), (_, src) => {
        const file = path.resolve(publicRoot, src);
        if (!file.startsWith(partialsRoot + path.sep)) throw new Error(`Invalid HTML include: ${src}`);
        if (stack.includes(file)) throw new Error(`Recursive HTML include: ${src}`);
        return expand(fs.readFileSync(file, 'utf8'), [...stack, file]);
    });
    return {
        name: 'lumex-html-components',
        transformIndexHtml: {
            order: 'pre',
            handler(html) {
                return expand(html);
            }
        }
    };
}

export default defineConfig({
  root: 'public',
  publicDir: false,
  plugins: [
    htmlComponents(),
    copyWidgetCatalog(),
    copyDevicePacks(),
    copyMaterialFonts(),
    copyStaticDirectory('js', 'js'),
    copyStaticDirectory('styles', 'styles')
  ],
  build: {
    outDir: '../dist-web',
    emptyOutDir: true
  }
});
