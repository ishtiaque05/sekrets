class Sekrets < Formula
  desc "Quantum-hardened local password manager and encrypted secrets CLI"
  homepage "https://github.com/ishtiaque05/sekrets"
  version "0.3.1"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/ishtiaque05/sekrets/releases/download/v#{version}/sekrets-macos-aarch64.tar.gz"
      sha256 "REPLACE_WITH_MACOS_AARCH64_SHA256"
    end

    on_intel do
      url "https://github.com/ishtiaque05/sekrets/releases/download/v#{version}/sekrets-macos-x86_64.tar.gz"
      sha256 "REPLACE_WITH_MACOS_X86_64_SHA256"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/ishtiaque05/sekrets/releases/download/v#{version}/sekrets-linux-aarch64.tar.gz"
      sha256 "REPLACE_WITH_LINUX_AARCH64_SHA256"
    end

    on_intel do
      url "https://github.com/ishtiaque05/sekrets/releases/download/v#{version}/sekrets-linux-x86_64.tar.gz"
      sha256 "REPLACE_WITH_LINUX_X86_64_SHA256"
    end
  end

  def install
    bin.install "sekrets"
    bin.install "sekrets-gui" if File.exist?("sekrets-gui")

    if OS.linux?
      if File.exist?("assets/linux/sekrets-gui.desktop")
        (share/"applications").install "assets/linux/sekrets-gui.desktop"
      end
      if File.exist?("assets/icons/sekrets.svg")
        (share/"icons/hicolor/scalable/apps").install "assets/icons/sekrets.svg" => "sekrets-gui.svg"
      end
      if File.exist?("assets/icons/sekrets-256.png")
        (share/"icons/hicolor/256x256/apps").install "assets/icons/sekrets-256.png" => "sekrets-gui.png"
      end
    end
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/sekrets --version")
  end
end
