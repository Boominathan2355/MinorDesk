const express = require('express');
const http = require('http');
const { Server } = require('socket.io');

const app = express();
const server = http.createServer(app);
const io = new Server(server, {
    cors: {
        origin: "*",
        methods: ["GET", "POST"]
    }
});

const users = new Map();

io.on('connection', (socket) => {
    const id = socket.handshake.query.id;
    if (id) {
        users.set(id, socket.id);
        console.log(`User connected: ${id} (${socket.id})`);
    }

    socket.on('signal', (data) => {
        const targetSocketId = users.get(data.to);
        if (targetSocketId) {
            io.to(targetSocketId).emit('signal', {
                from: id,
                signal: data.signal
            });
        }
    });

    socket.on('disconnect', () => {
        users.delete(id);
        console.log(`User disconnected: ${id}`);
    });
});

const PORT = process.env.PORT || 3000;
server.listen(PORT, () => {
    console.log(`Signaling server running on port ${PORT}`);
});
