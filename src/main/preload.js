const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('electron', {
    getSources: () => ipcRenderer.invoke('get-sources'),
    sendInput: (input) => ipcRenderer.send('remote-input', input),
});
