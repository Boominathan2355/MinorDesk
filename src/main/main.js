import { app, BrowserWindow, ipcMain, desktopCapturer } from 'electron';
import path from 'path';
import { fileURLToPath } from 'url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

let mainWindow;

function createWindow() {
    mainWindow = new BrowserWindow({
        width: 1200,
        height: 800,
        webPreferences: {
            preload: path.join(__dirname, 'preload.js'),
            contextIsolation: true,
            nodeIntegration: false,
        },
        backgroundColor: '#1a1a1a',
        show: false,
    });

    if (process.env.NODE_ENV === 'development' || !app.isPackaged) {
        mainWindow.loadURL('http://localhost:5173');
        mainWindow.webContents.openDevTools();
    } else {
        mainWindow.loadFile(path.join(__dirname, '../renderer/dist/index.html'));
    }

    mainWindow.once('ready-to-show', () => {
        mainWindow.show();
    });

    mainWindow.on('closed', () => {
        mainWindow = null;
    });
}

app.whenReady().then(() => {
    createWindow();

    app.on('activate', () => {
        if (BrowserWindow.getAllWindows().length === 0) createWindow();
    });
});

app.on('window-all-closed', () => {
    if (process.platform !== 'darwin') app.quit();
});

// IPC handlers for screen sharing
ipcMain.handle('get-sources', async () => {
    const sources = await desktopCapturer.getSources({ types: ['window', 'screen'] });
    return sources.map(source => ({
        id: source.id,
        name: source.name,
        thumbnail: source.thumbnail.toDataURL(),
    }));
});

ipcMain.on('remote-input', (event, input) => {
    if (!mainWindow) return;

    // Since we couldn't install robotjs/nut-js, we use sendInputEvent for demonstration
    // within the active window. In a production environment with native permissions,
    // we would use robotjs.moveMouse, robotjs.mouseClick, etc.

    if (input.type.startsWith('mouse')) {
        mainWindow.webContents.sendInputEvent({
            type: input.type === 'mousemove' ? 'mouseMove' :
                input.type === 'mousedown' ? 'mouseDown' : 'mouseUp',
            x: Math.floor(input.x * 1200), // Scale to current window size for demo
            y: Math.floor(input.y * 800),
            button: input.button === 0 ? 'left' : input.button === 2 ? 'right' : 'middle',
            clickCount: 1
        });
    } else if (input.type.startsWith('key')) {
        mainWindow.webContents.sendInputEvent({
            type: input.type === 'keydown' ? 'keyDown' : 'keyUp',
            keyCode: input.key
        });
    }
});
