# call_GPT - Remote Computer Control via Mobile

## Vision

A mobile-first app that lets you **control your computer remotely** from your phone — anywhere with internet access (travelling, gym, outdoors). It acts as a bridge between your phone and your PC, giving you:

1. **Screen mirroring & navigation** — see your computer screen on your phone, move the cursor, click, scroll, and type as if you were sitting in front of it.
2. **AI-powered command execution** — use AI tools on your computer directly from the mobile app.
3. **Voice control** — speak commands naturally and have them executed on your PC without touching the screen.

---

## Core Features

### Phase 1: Remote Desktop Connection
- [ ] Set up a server on the PC that streams the screen to the mobile client
- [ ] Implement touch-to-mouse mapping (tap = click, drag = mouse move, pinch = zoom)
- [ ] Virtual keyboard overlay for typing on the PC from the phone
- [ ] Scroll and gesture support
- [ ] Low-latency screen streaming (WebRTC or similar)
- [ ] Secure connection via authentication (PIN / token-based pairing)

### Phase 2: AI Tool Integration
- [ ] Connect to local AI tools running on the PC (Claude, GPT, local LLMs)
- [ ] Send prompts from the mobile app and get responses displayed on phone
- [ ] Execute AI-generated commands on the PC (file operations, code execution, web searches)
- [ ] Chat-style interface on mobile to interact with AI tools
- [ ] Context-aware AI — AI can see what's on your screen and act on it

### Phase 3: Voice Command System
- [ ] Speech-to-text on the mobile app (use device mic)
- [ ] Natural language command parsing (e.g., "open VS Code and run the tests")
- [ ] AI interprets voice commands and translates them into PC actions
- [ ] Continuous listening mode (hands-free operation)
- [ ] Voice feedback / text-to-speech for responses
- [ ] Wake word support (e.g., "Hey GPT, ...")

### Phase 4: Polish & Advanced Features
- [ ] Multi-monitor support
- [ ] File transfer between phone and PC
- [ ] Clipboard sync (copy on phone, paste on PC and vice versa)
- [ ] Session persistence (reconnect without re-pairing)
- [ ] Notification forwarding (PC notifications on phone)
- [ ] Macro recording — save and replay sequences of commands

---

## Architecture

```
┌─────────────────┐         internet          ┌─────────────────────┐
│   MOBILE APP    │ ◄──────────────────────►  │    PC SERVER        │
│                 │    secure websocket /      │                     │
│  - Touch input  │    WebRTC connection       │  - Screen capture   │
│  - Voice input  │                            │  - Input injection  │
│  - AI chat UI   │                            │  - AI tool runner   │
│  - Screen view  │                            │  - Command executor │
└─────────────────┘                            └─────────────────────┘
       │                                                │
       │  speech-to-text                                │
       │  (on-device or cloud)                          │  AI tools
       ▼                                                ▼
   Voice commands                              Claude / GPT / Local LLM
   parsed to actions                           execute tasks on PC
```

### Tech Stack (Proposed)

| Component         | Technology                                          |
|-------------------|-----------------------------------------------------|
| Mobile app        | React Native or Flutter (cross-platform iOS/Android)|
| PC server         | Python (FastAPI / WebSocket server)                 |
| Screen streaming  | WebRTC or custom frame-based streaming              |
| Input control     | pyautogui / pynput (mouse & keyboard simulation)    |
| Voice-to-text     | Whisper (local) or cloud STT API                    |
| AI integration    | Claude API / OpenAI API / local LLM via Ollama      |
| Networking        | WebSocket over TLS, with optional Tailscale/ngrok   |
| Authentication    | Token-based pairing with QR code scan               |

---

## How It Works (User Flow)

1. **Start the PC server** — run the call_GPT server app on your computer.
2. **Open the mobile app** — scan a QR code or enter a pairing code to connect.
3. **See your screen** — your PC desktop streams live to your phone.
4. **Touch to control** — tap, swipe, and type to control your PC.
5. **Talk to command** — press the mic button (or use wake word) and say what you want done.
6. **AI does the work** — AI interprets your command, executes it on the PC, and you see the result.

---

## Security Considerations

- All connections encrypted (TLS / DTLS)
- PIN or QR-code-based device pairing
- Session timeout after inactivity
- Option to restrict AI command scope (no destructive commands without confirmation)
- Firewall-friendly tunneling (Tailscale, ngrok, or Cloudflare Tunnel)

---

## Getting Started (Next Steps)

1. Initialize the project structure (server + mobile app)
2. Build a minimal PC server that captures screen and accepts WebSocket connections
3. Build a minimal mobile client that displays the stream and sends touch events
4. Add basic mouse/keyboard control
5. Integrate AI chat (send prompt from phone, get response)
6. Add voice input pipeline
7. Iterate and expand features per the phases above
