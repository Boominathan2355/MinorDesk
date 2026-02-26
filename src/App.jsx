import React, { useState, useEffect, useRef } from 'react';
import './App.css';
import WebRTCManager from './renderer/utils/webrtc';
import { initSocket } from './renderer/utils/signaling';
import RemoteView from './renderer/components/RemoteView';

function App() {
  const [remoteId, setRemoteId] = useState('');
  const [myId] = useState('MD-' + Math.random().toString(36).substr(2, 6).toUpperCase());
  const [isConnecting, setIsConnecting] = useState(false);
  const [remoteStream, setRemoteStream] = useState(null);

  const socketRef = useRef(null);
  const rtcRef = useRef(null);

  useEffect(() => {
    socketRef.current = initSocket(myId);

    rtcRef.current = new WebRTCManager(socketRef.current, (stream) => {
      console.log('Received remote stream');
      setRemoteStream(stream);
      setIsConnecting(false);
    });

    socketRef.current.on('signal', ({ from, signal }) => {
      rtcRef.current.handleSignal(from, signal);
    });

    // Handle incoming input events if we are the "host"
    socketRef.current.on('remote-input', ({ input }) => {
      window.electron.sendInput(input);
    });

    return () => {
      if (socketRef.current) socketRef.current.disconnect();
    };
  }, [myId]);

  const handleConnect = async () => {
    if (!remoteId) return;
    setIsConnecting(true);

    try {
      const sources = await window.electron.getSources();
      const source = sources[0]; // Primary screen

      const stream = await navigator.mediaDevices.getUserMedia({
        audio: false,
        video: {
          mandatory: {
            chromeMediaSource: 'desktop',
            chromeMediaSourceId: source.id,
            minWidth: 1280,
            maxWidth: 1280,
            minHeight: 720,
            maxHeight: 720
          }
        }
      });
      rtcRef.current.initiateConnection(remoteId, stream);
    } catch (e) {
      console.error('Failed to get stream:', e);
      alert('Screen recording permission denied or error occurred.');
      setIsConnecting(false);
    }
  };

  const handleInput = (input) => {
    if (socketRef.current && remoteId) {
      socketRef.current.emit('remote-input', { to: remoteId, input });
    }
  };

  if (remoteStream) {
    return (
      <div className="remote-session">
        <div className="session-header glass-card">
          <div className="session-info">
            <span className="live-dot"></span>
            <span>Live Session: {remoteId}</span>
          </div>
          <button className="btn-danger" onClick={() => window.location.reload()}>End Session</button>
        </div>
        <div className="view-container">
          <RemoteView stream={remoteStream} onInput={handleInput} />
        </div>
      </div>
    );
  }

  return (
    <div className="app-container">
      <header className="app-header">
        <div className="logo-container">
          <div className="logo-icon"></div>
          <h1>MinorDesk</h1>
        </div>
        <div className="status-badge">
          <span className="status-dot online"></span>
          Ready to Connect
        </div>
      </header>

      <main className="dashboard">
        <div className="glass-card main-card">
          <section className="id-section">
            <h2>Your Computer ID</h2>
            <p className="id-description">Share this ID to allow someone to control your computer</p>
            <div className="my-id-display">
              <code>{myId}</code>
              <button className="copy-btn" onClick={() => navigator.clipboard.writeText(myId)}>Copy</button>
            </div>
          </section>

          <div className="divider"></div>

          <section className="connect-section">
            <h2>Connect to Remote</h2>
            <div className="input-group">
              <input
                type="text"
                placeholder="Enter Remote ID (e.g. MD-A1B2C3)"
                className="input-glass"
                value={remoteId}
                onChange={(e) => setRemoteId(e.target.value)}
              />
              <button
                className="btn-primary"
                onClick={handleConnect}
                disabled={isConnecting}
              >
                {isConnecting ? 'Establishing Link...' : 'Start Control'}
              </button>
            </div>
          </section>
        </div>

        <aside className="recent-connections">
          <h3>Recent Connections</h3>
          <div className="glass-card recent-list">
            <p className="empty-msg">No history yet</p>
          </div>
        </aside>
      </main>

      <footer className="app-footer">
        <p>🔒 End-to-End Encrypted Selection • Peer-to-Peer</p>
      </footer>
    </div>
  );
}

export default App;
