import "./PowerStrip.css";

function PowerStrip() {
  const handleNotesClick = () => {
    console.log("Notes clicked");
  };

  const handleClipboardClick = () => {
    console.log("Clipboard clicked");
  };

  const handleBrowserClick = () => {
    console.log("Browser clicked");
  };

  const handleSettingsClick = () => {
    console.log("Settings clicked");
  };

  const handlePrivacyClick = () => {
    console.log("Privacy clicked");
  };

  return (
    <div className="powerstrip">
      <button className="powerstrip-button" onClick={handleNotesClick} title="Notes">
        <span className="icon">📝</span>
        <span className="label">Notes</span>
      </button>

      <button className="powerstrip-button" onClick={handleClipboardClick} title="Clipboard">
        <span className="icon">📋</span>
        <span className="label">Clipboard</span>
      </button>

      <button className="powerstrip-button" onClick={handleBrowserClick} title="Mini Browser">
        <span className="icon">🌐</span>
        <span className="label">Browser</span>
      </button>

      <button className="powerstrip-button" onClick={handleSettingsClick} title="Settings">
        <span className="icon">⚙️</span>
        <span className="label">Settings</span>
      </button>

      <button className="powerstrip-button" onClick={handlePrivacyClick} title="Privacy Mode">
        <span className="icon">🔒</span>
        <span className="label">Privacy</span>
      </button>
    </div>
  );
}

export default PowerStrip;
