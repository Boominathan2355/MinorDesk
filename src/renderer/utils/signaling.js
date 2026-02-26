import { io } from 'socket.io-client';

const SIGNALING_SERVER = 'http://localhost:3000';

export const initSocket = (myId) => {
    const socket = io(SIGNALING_SERVER, {
        query: { id: myId }
    });

    return socket;
};
