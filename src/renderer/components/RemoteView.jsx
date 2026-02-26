import React, { useRef, useEffect } from 'react';

const RemoteView = ({ stream, onInput }) => {
    const videoRef = useRef(null);

    useEffect(() => {
        if (videoRef.current && stream) {
            videoRef.current.srcObject = stream;
        }
    }, [stream]);

    const handleMouseEvent = (e) => {
        if (!videoRef.current) return;
        const rect = videoRef.current.getBoundingClientRect();
        const x = (e.clientX - rect.left) / rect.width;
        const y = (e.clientY - rect.top) / rect.height;

        onInput({
            type: e.type,
            x,
            y,
            button: e.button
        });
    };

    const handleKeyEvent = (e) => {
        onInput({
            type: e.type,
            key: e.key,
            keyCode: e.keyCode,
            shift: e.shiftKey,
            ctrl: e.ctrlKey,
            alt: e.altKey
        });
    };

    return (
        <div className="remote-view-container" onKeyDown={handleKeyEvent} tabIndex="0">
            <video
                ref={videoRef}
                autoPlay
                playsInline
                onMouseMove={handleMouseEvent}
                onMouseDown={handleMouseEvent}
                onMouseUp={handleMouseEvent}
                onContextMenu={(e) => e.preventDefault()}
            />
        </div>
    );
};

export default RemoteView;
