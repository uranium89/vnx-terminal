<p align="center">
  <img src="assets/banner.svg" alt="vnx-terminal" width="100%" />
</p>

<p align="center">
  <a href="https://github.com/uranium89/vnx-terminal/releases/latest">
    <img src="https://img.shields.io/github/v/release/uranium89/vnx-terminal?style=flat-square&logo=github&label=release&color=e67e22" alt="Latest Release" />
  </a>
  <a href="https://github.com/uranium89/vnx-terminal">
    <img src="https://img.shields.io/badge/repo-uranium89%2Fvnx--terminal-2f6f9f?style=flat-square&logo=github" alt="GitHub Repo" />
  </a>
  <a href="https://www.rust-lang.org">
    <img src="https://img.shields.io/badge/rust-stable-000000?style=flat-square&logo=rust" alt="Rust" />
  </a>
  <a href="https://ratatui.rs">
    <img src="https://img.shields.io/badge/tui-ratatui-1b8a7a?style=flat-square" alt="Ratatui" />
  </a>
</p>

<p align="center">
  <a href="https://github.com/uranium89/vnx-terminal/actions/workflows/ci.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/uranium89/vnx-terminal/ci.yml?branch=main&style=flat-square&label=CI%20%26%20DevSecOps" alt="CI Status" />
  </a>
  <a href="https://github.com/uranium89/vnx-terminal/releases">
    <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Ubuntu%20%7C%20Windows-5c6bc0?style=flat-square" alt="Platform Support" />
  </a>
  <a href="https://github.com/uranium89/vnx-terminal/issues">
    <img src="https://img.shields.io/github/issues/uranium89/vnx-terminal?style=flat-square&color=8cb369" alt="Issues" />
  </a>
  <a href="https://github.com/uranium89/vnx-terminal/stargazers">
    <img src="https://img.shields.io/github/stars/uranium89/vnx-terminal?style=flat-square&color=f5c542" alt="Stars" />
  </a>
</p>

<p align="center">
  <a href="#cài-đặt--chạy">Cài đặt</a> ·
  <a href="#kiến-trúc">Kiến trúc</a> ·
  <a href="#tính-năng--phím-tắt">Tính năng & phím tắt</a> ·
  <a href="https://github.com/uranium89/vnx-terminal/releases">Releases</a> ·
  <a href="https://github.com/uranium89/vnx-terminal/issues/new">Báo lỗi</a> ·
  <a href="https://github.com/uranium89/vnx-terminal/issues/new">Đề xuất tính năng</a>
</p>

Terminal (TUI) hỗ trợ nhà đầu tư Việt Nam phân tích cổ phiếu (HOSE/HNX/UPCOM) — **built with Rust + `ratatui`**.

Dữ liệu: [FireAnt API](https://restv2.fireant.vn/swagger/docs/v1) (anonymous JWT). Chỉ đọc dữ liệu, không đặt lệnh.

> ⚠️ Chỉ mang tính tham khảo — không phải lời khuyên đầu tư.

## Cài đặt & chạy

### Cài đặt nhanh từ Release (macOS / Ubuntu / Windows)

**macOS (Intel & Apple Silicon) / Ubuntu (x86_64):**
```bash
curl -fsSL https://raw.githubusercontent.com/uranium89/vnx-terminal/main/scripts/install.sh | bash
vnx
```

**Windows (PowerShell):**
```powershell
irm https://raw.githubusercontent.com/uranium89/vnx-terminal/main/scripts/install.ps1 | iex
vnx
```

Hoặc tải file nén + `checksums.sha256` trực tiếp tại [GitHub Releases](https://github.com/uranium89/vnx-terminal/releases).

### Build từ mã nguồn

Yêu cầu: Rust toolchain (`rustc` + `cargo`).

```bash
cargo build --release
./target/release/vnx
```

Hoặc chạy trực tiếp:

```bash
cargo run --release
```

Chạy unit test:

```bash
cargo test
```

## Cấu hình

Tự động tạo lần đầu tại `~/.config/vnx/` (hoặc `$XDG_CONFIG_HOME/vnx/`):
- `config.yaml`: `language` (`vi`/`en`), `watchlist`, `poll_interval`, `alerts`
- `portfolio.yaml`: danh mục nắm giữ thủ công (`holdings: [{symbol, qty, avg_cost}]`) — giữ nguyên các trường YAML phụ khi chỉnh sửa từ terminal

## Kiến trúc

```text
src/
├── main.rs          # Entry point, tokio runtime, background polling task, crossterm event loop
├── app.rs           # Centralized App state, Screen stack, Modal dialogs, key handlers, async dispatch
├── config.rs        # Load/save YAML (config.yaml & portfolio.yaml)
├── fireant.rs       # FireAnt REST client (reqwest, anonymous login, auto re-login on 401, unit conversion)
├── feed.rs          # VN market hours (open / lunch / closed, Asia/Ho_Chi_Minh)
├── alerts.rs        # In-app price alert engine (fires once per session)
├── signals.rs       # Pure signal functions (SMA, MA20/50, 52w high distance, foreign streak, prop net)
├── i18n.rs          # Bilingual vi (default) / en string table & number formatting
└── ui/
    ├── mod.rs       # Top-level renderer, centered modals, toast notifications
    ├── charts.rs    # Custom stock chart widgets:
    │                #   - CandlestickChart (half-block 2× vertical resolution, VN colors, MA20/MA50 overlay)
    │                #   - VolumeBarChart (8-level sub-pixel bars aligned 1:1 with candles)
    │                #   - Braille mini price preview chart
    ├── watchlist.rs # Price board, sorting, CRUD watchlist, mini price preview
    ├── detail.rs    # Fundamentals, dividend history, signals, 1Y OHLC + volume, news
    ├── financials.rs# 4-period financial statements (income, balance sheet, cash flow in VND bn)
    ├── portfolio.rs # Manual holdings with live P&L, CRUD positions, mini price preview
    ├── market.rs    # Indices (VNINDEX/VN30/HNXINDEX), top 10 movers, top 5 industries
    └── screener.rs  # Signal screener over watchlist + top movers with toggleable filters
```

## Tính năng & phím tắt

### Chung
- `L`: Chuyển đổi Tiếng Việt / English (tự lưu vào `config.yaml`)
- `Esc`: Đóng modal / quay lại màn hình trước
- `Q` / `Ctrl+C`: Thoát (trên màn hình BCTC, `Q` chọn kỳ quý)

### Watchlist (Bảng giá)
- `↑`/`↓` hoặc `j`/`k`: Di chuyển dòng (biểu đồ Braille phía dưới tự cập nhật)
- `G`: Đổi thứ tự sắp xếp (Thứ tự gốc → % giảm dần → % tăng dần)
- `A`: Thêm mã mới (tự lưu `config.yaml`, cập nhật polling và tải giá ngay)
- `E`: Sửa mã đang chọn
- `D` → `Y`: Xoá mã đang chọn (giữ tối thiểu 1 mã)
- `Enter`: Mở chi tiết cổ phiếu
- `M`: Tổng quan thị trường · `S`: Bộ lọc cổ phiếu · `P`: Danh mục đầu tư

### Chi tiết cổ phiếu
- Chỉ số cơ bản: P/E, P/B, ROE (kèm trung bình ngành), EPS, vốn hóa, vùng 52 tuần, tỷ suất cổ tức, KL TB 10 phiên
- **Lịch sử cổ tức** nhiều năm (tiền mặt ₫/cp & cổ phiếu %, mới nhất lên đầu)
- Tín hiệu định giá, xu hướng (MA50, khoảng cách đỉnh 52w), dòng tiền khối ngoại
- **Biểu đồ nến 1 năm** (`CandlestickChart` + MA20 xanh lơ / MA50 vàng) & **biểu đồ khối lượng**
- Tin tức & bài viết gần đây
- `j`/`k` hoặc `↑`/`↓`: Cuộn cột thông tin · `F`: Báo cáo tài chính · `R`: Tải lại

### Báo cáo tài chính (BCTC)
- 4 kỳ gần nhất (tỷ ₫): Kết quả kinh doanh, Cân đối kế toán, Lưu chuyển tiền tệ
- `Q`: Theo quý · `Y`: Theo năm · `Esc`: Quay lại

### Danh mục đầu tư
- `A`: Thêm vị thế (`Tab` chuyển ô, `Enter` lưu) · `E`: Sửa số lượng & giá vốn · `D` → `Y`: Xoá
- `R`: Cập nhật giá · `Enter`: Mở chi tiết mã

### Tổng quan thị trường
- Chỉ số `VNINDEX`, `VN30`, `HNXINDEX` · Top 10 cổ phiếu biến động · Top 5 ngành biến động
- `R`: Làm mới · `Enter`: Mở chi tiết mã biến động

### Bộ lọc cổ phiếu (Screener)
- Quét watchlist + top movers (tối đa 20 mã)
- `1`: P/E < ngành · `2`: P/B < ngành · `3`: Trên MA50 · `4`: KN mua ròng ≥ 3 phiên
- `R`: Quét lại · `Enter`: Mở chi tiết mã

## Ghi chú API FireAnt

- Base URL: `https://restv2.fireant.vn` (bắt buộc gửi browser `User-Agent`).
- Auth: `POST /authentication/anonymous-login` → JWT (~7 ngày), tự động đăng nhập lại khi nhận `401`.
- Giá từ `historical-quotes` tính theo nghìn VND (`unit = 1000`); `low52Week` / `high52Week` cũng theo nghìn VND — được quy đổi một lần tại `src/fireant.rs`.
- `historical-quotes` giới hạn 20 dòng/request — client tự phân trang theo cửa sổ 27 ngày.
- REST v1 không có endpoint giá intraday; `PollingFeed` đọc dòng ngày mới nhất (cập nhật trong phiên) và giữ snapshot ngày cuối khi ngoài giờ giao dịch.
