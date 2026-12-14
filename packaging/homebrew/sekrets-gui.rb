cask "sekrets-gui" do
  version "0.3.1"
  sha256 "REPLACE_WITH_UNIVERSAL_DMG_SHA256"

  url "https://github.com/ishtiaque05/sekrets/releases/download/v#{version}/Sekrets-#{version}-universal.dmg"
  name "Sekrets"
  desc "Quantum-hardened local password manager"
  homepage "https://github.com/ishtiaque05/sekrets"

  app "Sekrets.app"

  # Normal uninstall preserves the user's encrypted vault and configuration.
  # Only `brew uninstall --zap sekrets-gui` removes application data.
  zap trash: [
    "~/Library/Application Support/sekrets",
    "~/Library/Preferences/com.ishtiaque05.sekrets-gui.plist",
  ]
end
