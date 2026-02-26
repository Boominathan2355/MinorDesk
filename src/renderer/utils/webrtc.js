import SimplePeer from 'simple-peer';

class WebRTCManager {
    constructor(socket, onStream) {
        this.socket = socket;
        this.onStream = onStream;
        this.peers = {};
    }

    createPeer(id, initiator, stream = null) {
        const peer = new SimplePeer({
            initiator,
            trickle: false,
            stream,
            config: {
                iceServers: [
                    { urls: 'stun:stun.l.google.com:19302' },
                    { urls: 'stun:global.stun.twilio.com:3478?transport=udp' }
                ]
            }
        });

        peer.on('signal', (data) => {
            this.socket.emit('signal', { to: id, signal: data });
        });

        peer.on('stream', (remoteStream) => {
            this.onStream(remoteStream);
        });

        peer.on('error', (err) => console.error('Peer error:', err));

        return peer;
    }

    handleSignal(from, signal) {
        if (!this.peers[from]) {
            this.peers[from] = this.createPeer(from, false);
        }
        this.peers[from].signal(signal);
    }

    initiateConnection(remoteId, stream) {
        this.peers[remoteId] = this.createPeer(remoteId, true, stream);
    }
}

export default WebRTCManager;
