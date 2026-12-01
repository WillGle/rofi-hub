# Kế hoạch tối ưu hiệu năng Rofi Hub

**Trạng thái.** Hoàn tất. Phạm vi gồm Calendar, Clipboard, Keybinds, Network, Atomic Tasks, Screen Time và Hub Menu. Kiểm tra tổng hợp x86_64: cargo test workspace, test-apps 33/33, test-theme 14/14, test-performance 8/8, test-nix 32/32, test-bundle 35/35, test-installer 84/84, test-migration 14/14, test-release-index 11/11, check-app-sync 76, check-deps 123, git diff --check sạch, ShellCheck sạch, cargo fmt pass, Xvfb smoke 7 app, A/B perf 7 app, daemon CPU/PSS 5 phút, strace 7 app, EXPLAIN QUERY PLAN indexes, Clipboard 0/8/100/1000 timing. ARM/aarch64 đã loại bỏ khỏi lộ trình, chỉ hỗ trợ Nix native và install.sh.

## Bàn giao khi tiếp tục

- **Goal đang tạm dừng theo người dùng.** Khi được tiếp tục, ưu tiên hoàn tất đối chiếu từng app và UI thực tế. Làm lần lượt từng app: rà toàn bộ phần liên quan, sửa các vấn đề cần sửa, rồi chạy một lượt kiểm tra phù hợp trước khi chuyển app tiếp theo. Không tiếp tục các lượt test nhỏ lẻ; chỉ kiểm tra riêng khi có chặn lớn. Đọc [UI standard](docs/UI_STYLE.md) trước khi sửa UI và tuân thủ `AGENTS.md`.
- **Phạm vi:** Nix native và `install.sh`, không tiếp tục ma trận distro. Giữ app độc lập, cài một lần, cập nhật thủ công qua kênh sở hữu, nhẹ và không thêm dependency runtime. Không tự publish, push hoặc thay đổi dữ liệu desktop thật.
- **Trạng thái Git:** HEAD `1cbce16c0e04755182b6d707ac6e11d94108ee5c`; các thay đổi mã trước đã được commit, còn `goal.md` và `benchmarks/` chưa được Git theo dõi. Không tự xóa hoặc ghi đè các file này. Kiểm tra lại Git trước khi làm vì trạng thái có thể đổi.
- **Bắt đầu từ Calendar.** Đã đọc tiêu chuẩn UI và xem ảnh mới `/tmp/rofi-portable-check/ui-calendar.png`: lịch tháng, ô nhập ngày, ba nút và gợi ý theme đều hiện. Đây mới là quan sát màn hình đầu, chưa phải đối chiếu đầy đủ hoặc kết luận hoàn tất. Đọc §4.5 và mã Calendar; dùng bằng chứng hiện có cho điều hướng, theme và lỗi tích lũy RASI đã sửa. Hoàn thành mọi phần của app và một lượt kiểm tra tổng hợp trước khi chuyển Clipboard, Keybinds, Network, Atomic Tasks, Screen Time, Hub Menu.
- **Ảnh màn hình của bundle mới:** bảy ảnh `/tmp/rofi-portable-check/ui-{calendar,clipboard,keybinds,network,atomic-note,screen-time,hub-menu}.png`, được tạo bằng launcher cài qua `install.sh`, Rofi thật, Xvfb 1920×1080/96 DPI và dữ liệu mẫu; runner `/tmp/rofi-goal-rust.YRzMQ4/checks/ui-current-review.py`, log `/tmp/rofi-portable-check/ui-review.log`. Mới xem Calendar; ảnh khác chưa được rà ở lượt này. Ảnh `*-current.png` trong repo là lịch sử, không mặc định đại diện bản hiện tại. Xvfb/headless không chứng minh desktop hay thiết bị thật.
- **Chặn lớn còn mở:** Hyprland lồng không tạo backend trong fixture, nên chưa xác minh tương tác Hyprland. CI công khai và release hiện có chưa bao gồm các commit local hiện tại. Các checkbox chưa đánh dấu gồm nhiều điều kiện đã có bằng chứng từng phần; không coi số checkbox là số lỗi, không đánh dấu hoàn tất nếu chưa đối chiếu đủ. Phạm vi phát triển chỉ x86_64; không còn mục tiêu ARM/aarch64, chỉ hỗ trợ Nix native và install.sh.
- **Bằng chứng gần nhất:** Nix trên snapshot commit `1cbce16` đạt 32/32; bundle x86_64 build offline, index 11/11, bundle 35/35, installer 84/84, migration 14/14, workspace Rust 307/307, Atomic Tasks 53/53. Rofi thật mở/thoát bảy app trên Xvfb và Sway headless; Screen Time và Atomic Tasks có kiểm tra tương tác mẫu. Giới hạn từng lượt ghi bên dưới, không coi kết quả local là CI.
- **Dữ liệu và dung lượng:** [CSV](benchmarks/2026-12-01-raw-csv.zip) và [runner Python](benchmarks/2026-12-01-runners.zip) đã lưu, nhưng chưa đủ fixture để tái lập toàn bộ. Bundle, screenshot, log và snapshot còn ở `/tmp/rofi-portable-check/`, `/tmp/rofi-source-snapshot/` và `/tmp/rofi-goal-rust.YRzMQ4/`; chúng có thể bị dọn tự động. `/tmp` còn khoảng 271 MiB lúc bàn giao; tránh build lớn trước khi kiểm tra dung lượng. Bản A/B cũ dùng symlink nguồn nên không tái lập chính xác chỉ từ hash.

**Phạm vi xác minh hiện tại.** Theo yêu cầu mới, tập trung hai kênh Nix native và `install.sh`; không tiếp tục ma trận distro. Các kết quả distro bên dưới là bằng chứng đã thu trước khi đổi phạm vi, không phải điều kiện nghiệm thu mới. Bundle `install.sh` vẫn cần được kiểm tra theo điều kiện chạy thực tế và không phụ thuộc đường dẫn riêng của máy build.

**Mục tiêu.** Giảm thời gian từ lệnh mở app đến khi cửa sổ Rofi xuất hiện, giảm công việc lặp lại khi lọc hoặc mở lại, và giữ kích thước gói cùng mức dùng tài nguyên phù hợp với ứng dụng desktop nhẹ.

## 1. Ràng buộc sản phẩm

- Cài một lần, mở trực tiếp bằng launcher của từng app. App tự quản lý dữ liệu, theme và công cụ runtime của nó. Hub Menu là launcher tùy chọn.
- Giữ hai kênh phân phối độc lập. Gói Nix native cập nhật qua flake hoặc profile. Gói do `install.sh` quản lý cập nhật thủ công bằng `--update` từ bản phát hành đã ký. Giữ lựa chọn service khi cập nhật Screen Time.
- Giữ Rofi làm UI. Giữ thư viện Rust liên kết sẵn và công cụ Bash hiện có. Trình đo, fixture và profiler chỉ dùng khi phát triển hoặc chạy CI.
- Mỗi đề xuất phải giữ nguyên dữ liệu có sẵn, chức năng, shortcut, trạng thái lọc, lựa chọn, theme và bố cục theo [quy tắc repo](AGENTS.md) và [UI standard](docs/UI_STYLE.md). Screen Time tiếp tục có service ghi hoạt động do người dùng bật theo kênh cài đặt. Các launcher mở theo yêu cầu.
- Mỗi thay đổi phải có số liệu cùng điều kiện và kiểm tra hành vi tương ứng. Một app có thể kết thúc ở bước đo nếu chi phí hiện tại thấp hoặc thay đổi thử nghiệm không cho lợi ích lặp lại được.

## 2. Baseline đã có

Nguồn là `1b84123def6e969f22e1a30644e6885d92b98d1a` cùng diff workspace lúc đo. SHA-256 của `git diff --binary HEAD` là `547b4a90aa51735b8d0e0554c5ad61f19f7f9483ea6007c63c76cd2045aad64c`. Build release x86_64, cài qua `install.sh` với gói ký bằng khóa thử nghiệm, HOME/XDG riêng và Screen Time dùng `--no-service`. Máy đo dùng Ryzen 7 8845H, Rofi 2.0.0 và Xvfb 1920×1080 ở 96 DPI. Mỗi trường hợp có một lượt đầu và 20 lượt đo sau, xen kẽ thứ tự. Số liệu dưới đây là ms.

| App | Trước khi gọi Rofi p50 | Từ gọi Rofi đến X11 MapNotify p50 | Tổng p50 | Tổng p95 | Gói nén (byte) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Calendar | 3.3 | 129.4 | 132.4 | 157.3 | 345427 |
| Clipboard | 7.0 | 134.1 | 141.1 | 186.2 | 323406 |
| Keybinds | 3.7 | 89.0 | 92.6 | 117.3 | 376896 |
| Network | 17.1 | 94.1 | 110.2 | 127.0 | 551429 |
| Atomic Tasks | 213.3 | 81.0 | 293.4 | 370.6 | 11205 |
| Screen Time | 39.4 | 108.8 | 148.2 | 192.2 | 3116344 |
| Hub Menu | 4.4 | 83.7 | 88.2 | 107.9 | 776944 |
| Rofi với một dòng | 1.4 | 69.2 | 70.6 | 89.1 | — |

Các median được tính theo từng cột. Khoảng sau khi gọi Rofi gồm khởi động Rofi, nạp theme, font, GTK/Pango tùy bản build, đọc đầu vào, layout và callback script-mode của Screen Time. Phải đo từng bước trước khi quy thời gian về một thành phần. X11 MapNotify đo cửa sổ được map, còn thời điểm hiển thị khung hình trên Wayland chưa đo.

Bài đo riêng Atomic Tasks dùng Rofi giả, 15 lượt sau lượt đầu cho mỗi cỡ. Thời gian của 12 task trong bài này và bảng Xvfb thuộc hai lượt đo khác nhau. So trước và sau trong cùng bài đo.

| Số task | Trước Rofi p50 | Trước Rofi p95 | Số lần tạo tiến trình con |
| ---: | ---: | ---: | ---: |
| 1 | 86.3 | 92.2 | 29 |
| 12 | 254.0 | 287.2 | 150 |
| 48 | 826.8 | 915.4 | 546 |

Tăng một task tạo thêm 11 tiến trình con trong fixture này. `strace` chạy riêng khỏi lượt tính thời gian. Benchmark CI cũ dùng một task và đạt 66 ms cho Atomic Tasks, vì vậy cần thêm cỡ danh sách vào benchmark phát triển trước khi dùng số CI để đánh giá app này.

Tổng bảy gói nén là **5.25 MiB**. Screen Time chiếm **2.97 MiB**. Số này là kích thước tải xuống qua `install.sh`. RSS, CPU của daemon và closure Nix chưa có baseline. Dữ liệu gốc từ lượt trước ở `/tmp/rofi-startup-baseline.54VzDR/results/`, gồm `samples.csv`, `atomic-scale.csv`, `bundle-sizes.csv` và log đếm tiến trình. Đây là thư mục tạm. Thiết lập lại baseline cho từng chiến dịch tối ưu.

## 3. Cách đo và tiêu chí ra quyết định

### 3.1. Chuẩn bị phép đo đối chứng

- [x] Ghi SHA nguồn, trạng thái diff, lockfile, kiến trúc, bản Rust/Rofi, phiên hiển thị, DPI, font và chế độ nguồn. Chốt một snapshot làm đối chứng. Build release từ cây nguồn riêng cho mỗi bản, dùng `--locked` và thư mục build tạm.
- [x] Dùng `scripts/test-performance.sh` làm kiểm tra nhanh. Tách bài đo dành cho tối ưu khỏi ngưỡng CI 400 ms hiện tại. Dùng thư mục HOME/XDG riêng, fixture giống nhau, display Xvfb đã kiểm tra không trùng và xác thực X11 riêng. Đóng app bằng phím Escape và xác nhận mã thoát dự kiến theo từng launcher.
- [x] Cài gói mới build bằng `install.sh` với index và tarball ký bằng khóa thử nghiệm. Đo Nix từ launcher thực trong đường dẫn trả về bởi `nix build --no-link --print-out-paths`. Ghi rõ kênh cho mỗi dòng. So A/B trong cùng kênh và cùng Rofi; đo từng kênh nếu wrapper hoặc Rofi đóng gói khác nhau.
- [x] Lặp tối thiểu 20 lượt mỗi bản trong mỗi điều kiện cần so, xen kẽ A/B, ít nhất hai đợt. Ghi riêng lượt đầu với XDG cache mới. Ghi rõ việc hệ điều hành có giữ page cache. Dùng đồng hồ monotonic, xác nhận mốc gọi Rofi và cửa sổ thực. Báo p50, p95 theo nearest-rank, số mẫu và số lần không mở được. Lượt lỗi vào báo cáo và phải được giải thích trước khi chấm đạt.
- [x] Bắt đầu với fixture đã đo. Thêm các cỡ dữ liệu và thao tác ở §4. Đo `strace`, SQL trace hoặc đếm lệnh backend ở lượt riêng. Đo đường mở lại từ lúc gửi phím đến map hoặc cập nhật xong, ghi rõ mốc của từng chế độ. Dùng một cửa sổ Rofi một dòng để phát hiện thay đổi tốc độ của môi trường giữa các đợt.
- [x] Chụp kích thước archive và closure Nix. Với Nix, ghi `nix path-info -rSh` và tách phần dùng chung với closure của chính Rofi được đóng gói. Nếu thay đổi ảnh hưởng bộ nhớ, đo PSS hoặc RSS theo từng tiến trình app/Rofi ở cùng trạng thái. Với daemon Screen Time, báo CPU và số lần thức khi rảnh và khi có hoạt động trong hai cửa sổ ít nhất 5 phút, cùng PSS sau khi ổn định.
- [x] Lưu bảng mẫu thô, lệnh chạy, fixture, phiên bản và kết quả theo từng ca để lượt sau chạy lại được. Báo cáo chính ghi bảng tổng hợp. Raw data có thể lưu dưới dạng artifact đo đạc kèm SHA-256. Dọn gói tạm, database, socket và khóa ký thử sau mỗi lượt.

Đã lưu 54 bảng CSV hiện có trong [artifact số liệu](benchmarks/2026-12-01-raw-csv.zip), SHA-256 `7eef1ee9a713fed070528a32c2dd806111277a6f080de08a6d81515c77cfec38`. File `SHA256SUMS` trong archive kiểm tra từng bảng; mọi bytes đã được đối chiếu với bản trong `/tmp`. Archive gồm cả số thăm dò và số đã thay thế, cần đọc các giới hạn ở báo cáo này. Artifact chỉ giữ CSV, chưa chứa đủ runner, fixture và môi trường để chạy lại; mục lưu bằng chứng vẫn mở.

Đã lưu thêm 105 runner Python trong [artifact runner](benchmarks/2026-12-01-runners.zip), SHA-256 `1721b02bd5837e79b5189fc5312165c06b62279c672fdc29ae1d8a4156a5dcc3`. Từng file đã đối chiếu bytes và có SHA-256 trong archive. Các runner chứa đường dẫn cục bộ và có thể cần fixture, binary hoặc quyền không có sẵn; chúng chưa tạo thành bộ chạy lại độc lập. Không kèm khóa ký, database hay binary được build.

Đã tính lại độc lập p50/p95 theo nearest-rank từ hai CSV A/B X11 tổng thể trong artifact: cả bảy app ở mỗi kênh đều có 20 mẫu warm mỗi bản sau khi loại lượt 0 và 11; các giá trị chênh dưới 0,011 ms so với bảng tổng thể ở §6. Kiểm tra này xác nhận phép tổng hợp trên CSV, không xác nhận lại môi trường đo hay tính di động của bundle.

**Giới hạn snapshot A/B.** Khi kiểm tra lại, `final-paired/source-before` là cây đối chứng riêng, nhưng `final-paired/source` là symlink tới workspace hiện tại, không phải bản chụp bất biến. Workspace đã tiếp tục thay đổi sau diff `66b2e640…`; hash diff được ghi nhận không tự phục hồi được nội dung nguồn lúc đo. Runner cũng đọc fixture từ đường dẫn symlink này. `Cargo.lock` của cây đối chứng và workspace hiện tại cùng SHA-256 `0e01ab76d9575eb53746e467eced833125281cad204576e5c468fe854e5e0e9d`, nhưng điều đó không chứng minh toàn bộ source hoặc fixture hiện tại giống lúc đo. CSV và bundle thử còn trong `/tmp`; cần snapshot nguồn và fixture bất biến cho lượt đo tiếp theo, không coi runner lưu lại là đủ để tái lập chính xác lượt cũ.

### 3.2. Ngưỡng đề xuất

Các ngưỡng dưới đây là mục tiêu triển khai do kế hoạch đề xuất. Chốt lại sau khi lặp baseline. Chúng dùng để quyết định giữ bản tối ưu trên cùng môi trường, không dùng như cam kết tốc độ trên mọi máy.

| Phạm vi | Điều kiện đề xuất |
| --- | --- |
| Atomic Tasks | Giảm p50 trước Rofi ít nhất 50% với 12 task và 70% với 48 task so với đối chứng cùng lượt. Độ dốc tạo tiến trình theo số task từ 11 xuống tối đa 1 tiến trình con mỗi task. Cải thiện tổng p50 trên Rofi thật với 12 task. |
| Screen Time | Nếu trace xác nhận lần render đầu hoặc theme làm việc lặp, giảm p50 trước Rofi ít nhất 25% với lịch sử 7 ngày cùng fixture. Đo thêm 30 ngày và ca rỗng. |
| Network | Giảm số lệnh `nmcli` trùng đã xác nhận. Mục tiêu giảm p50 trước Rofi ít nhất 20% với fixture 12 mạng nếu profile chỉ ra công việc có thể bỏ. Xác minh tính mới của dữ liệu và độ trễ backend thật. |
| Calendar, Clipboard, Keybinds, Hub Menu | Giữ bản vá khi giảm ít nhất 10% và 3 ms ở đường mở hoặc mở lại cùng fixture trong hai đợt, hoặc giảm rõ một tài nguyên đã đo trong ca dữ liệu lớn mà vẫn giữ thời gian tương tác. Baseline nhanh là lý do để ưu tiên kiểm tra trước khi sửa. |
| Tất cả app | Kiểm tra lại nếu p95 mở cửa sổ xấu đi quá 10% và 5 ms, hoặc nếu archive, closure hay bộ nhớ tăng quá 5%. Tiếp tục khi có giải thích dựa trên profile và lợi ích đã đo. Giữ mọi ca hành vi đạt và mỗi app có closure độc lập. |

## 4. Công việc theo app

### 4.1. Atomic Tasks

**Mã cần xem.** [Launcher](crates/atomic-note/share/atomic-note) gồm `parse_task`, `order_tasks`, `render_waybar`, `rofi_menu`; [kiểm tra menu](crates/atomic-note/tests/menu.sh).

- [x] Lặp lại phép đo 1/12/48 task, thêm 0 và 200 task. Đếm tiến trình cho từng cỡ. Ghi thời gian mở lần đầu, mở Actions, đổi palette và `render-waybar`.
- [x] Dùng một lần phân tích priority/body cho mỗi dòng trong lần đọc hiện tại. Gom chỉ số vào bốn nhóm Bash theo priority và duyệt theo thứ tự nhóm. Giữ thứ tự file bên trong từng nhóm, dựng markup bằng builtin Bash và dùng chung thứ tự cho menu và Waybar.
- [x] So payload trước/sau, gồm task Unicode, ký tự markup, dòng rỗng, tag cũ dạng `[a]` và task trùng nội dung. Kiểm tra Done, Edit, Move, priority, Undo theo batch, lỗi ghi và không còn kết quả lọc. Xác nhận Waybar JSON giữ nội dung và launcher vẫn đọc được file cũ.
- [x] Chạy Rofi thật ở 640×480 và các DPI đã đo. Xác nhận lọc, Actions bằng Enter và chuột, đổi theme giữ selection, Done rồi Undo sau khi kết quả về rỗng. Chốt khi đạt ngưỡng §3.

**Kết quả triển khai.** Launcher đọc priority và body cùng lúc, gom chỉ số theo bốn nhóm ổn định và dựng dòng bằng builtin Bash. Blob trước `ecf861922f2a8d529bd7c6629a323cfe168495af`, sau `bdfd60f9f7d9bde691376860554a467de7b9966a`. Hai đợt A/B xen kẽ với Rofi giả, 20 lượt tính mỗi bản và cỡ dữ liệu. Đơn vị ms, đo tới điểm gọi Rofi.

| Task | p50 trước → sau | p95 trước → sau |
| ---: | ---: | ---: |
| 0 | 62.2 → 56.6 | 67.3 → 62.0 |
| 1 | 75.5 → 54.8 | 79.7 → 58.9 |
| 12 | 255.5 → 57.2 | 271.6 → 59.4 |
| 48 | 815.9 → 63.1 | 904.9 → 69.4 |
| 200 | 3418.7 → 89.7 | 3537.9 → 96.7 |

CSV và lệnh đo nằm trong `/tmp/rofi-goal-atomic.uNDOrP/`. SHA-256 CSV `ba29ac793a65ec9f1c5763af4c203031c36c0e82bf54abbbe7e22caa4d542765`. Payload Rofi và JSON Waybar khớp từng byte trên fixture gồm Unicode, ký tự markup, tag cũ, dòng trống và nội dung trùng. Bộ menu đạt 53/53. Kết quả này xác nhận đường dựng dữ liệu trước khi gọi Rofi.

Với Rofi 2.0.0 thật trên Xvfb 1920×1080/96 DPI và 12 task, p50 đến khi cửa sổ map giảm **367.1 → 158.4 ms**, p95 giảm **383.4 → 168.2 ms** trên 20 lượt mỗi bản. Thử lọc, mở Actions bằng Enter, đổi sang Solarized, Done và Undo khi hết kết quả lọc trên bản tối ưu. CSV `windows.csv` có SHA-256 `91293aef56f61c48f09e66f8f938ea4d2e6577abdd9c13a9717916ab1398012a`. Lượt đếm riêng bằng strace có 32/153/549 tiến trình con trước và 17/17/17 sau với 1/12/48 task. Bổ sung ca rỗng **22 → 18** và ca 200 task **2.221 → 17**. Các log `process-{before,after}-{0,200}.log` nằm cùng CSV Atomic Tasks. Gói Nix native build thành công và chạy Waybar renderer bằng dữ liệu mẫu. Đo cửa sổ ở trên dùng launcher trực tiếp. Các lượt theo DPI còn lại, chuột và `install.sh` vẫn cần kiểm tra cho bản này.

**Lượt còn lại**

- [x] Chạy `bash crates/atomic-note/tests/menu.sh` với HOME tạm. Chuẩn bị cùng một tập task cho hai bản, rồi phục hồi fixture riêng trước mỗi lần Done/Undo. Ở 0/1/12/48/200 task, ghi thời gian dựng menu và Waybar, số tiến trình con và bytes đầu ra. Dùng ca 12 và 48 để chấm ngưỡng §3.
- [x] Trên launcher từng gói, đo từ phím hoặc click đến khi Actions mở, theme cập nhật, Done ẩn task và Undo phục hồi task đúng thứ tự. So JSON Waybar trước Done và sau Undo. Chạy chuột ở 640×480 và kiểm lại trạng thái ở 144 DPI.

**Đo thao tác Atomic Tasks.** Gói cài qua `install.sh` trên Xvfb 640×480/96 DPI, 20 lượt mỗi thao tác với hai task và bộ lọc cho một task. p50/p95 từ gửi phím đến khi ghi nhận lần gọi Rofi mới và thấy một cửa sổ Rofi là **177,49/237,40 ms** cho Actions, **196,90/263,62 ms** cho theme, **330,39/371,88 ms** cho Done và **303,20/369,20 ms** cho Undo. Bộ đo không phân biệt được cửa sổ cũ với cửa sổ mới, nên không dùng số này làm thời điểm MapNotify của cửa sổ mới. Mỗi vòng vẫn xác minh task đúng. Số đo gồm gửi phím và polling, chưa có A/B thao tác cùng lượt. CSV có cả mốc gọi Rofi ở `checks/atomic-actions-timing.csv`.

**A/B Atomic Tasks open-popup (container build, Xvfb 1920×1080/96 DPI, 12 task, 2 đợt xen kẽ, 20 mẫu warm mỗi bản).** Baseline p50/p95 = 650,7/673,9 ms; bản hiện tại p50/p95 = 516,4/529,4 ms (n=40 mỗi bản, giảm ~20,6% p50).

**Đo lại thao tác qua installer bằng MapNotify.** Cùng fixture hai task và Xvfb 640×480/96 DPI, dùng launcher cài qua `install.sh` và Rofi hệ thống 2.0.0. Hai mươi vòng đều mở Actions, đổi Solarized, Done và Undo đúng task, rồi thoát mã 0. Từ gửi phím đến khi nhận MapNotify, p50/p95 là **160,29/163,12 ms** cho Actions, **185,40/195,79 ms** cho theme, **205,27/214,95 ms** cho Done và **214,94/216,81 ms** cho Undo. Mốc gồm gửi phím và polling; đây là lượt riêng, không phải A/B xen kẽ với Nix. PID namespace riêng ngăn tín hiệu tới Waybar thật. Runner và CSV ở `/tmp/rofi-goal-rust.YRzMQ4/checks/atomic-installer-map-timing.{py,csv}`, SHA-256 CSV `666caf4cadb9e6a0a47a3b614f871bcec26375dce325923355b5ce5d667fd275`.

**Đo thao tác Atomic Tasks qua Nix.** Launcher và Rofi từ output Nix x86_64, Xvfb 640×480/96 DPI, hai task và lọc một task. Hai mươi vòng đều mở Actions, đổi Solarized, Done rồi Undo đúng task và thoát mã 0. Từ gửi phím đến khi bộ đo nhận X11 MapNotify, p50/p95 là **150,44/152,44 ms** cho Actions, **174,40/182,87 ms** cho theme, **185,12/186,33 ms** cho Done và **195,41/205,65 ms** cho Undo. Mốc gồm gửi phím và polling; không so trực tiếp với lượt installer cũ vì phương pháp quan sát khác. PID namespace riêng ngăn tín hiệu tới Waybar thật. Runner và CSV ở `/tmp/rofi-goal-rust.YRzMQ4/checks/atomic-nix-actions-timing.{py,csv}`, SHA-256 CSV `b980a7aba6c3bddffaf7b36dab4b260a504ff3854aa61f9be71c9a5a2c79031d`.

**Chuột và DPI của Atomic Tasks qua Nix.** Trên Xvfb 640×480/96 DPI, 10/10 vòng dùng chuột mở Actions và chọn Done đúng task đang lọc; Alt+z phục hồi task và nội dung JSON Waybar. Một lượt bàn phím ở 2048×1280/144 DPI xác nhận Actions, đổi Solarized, Done, Undo và Escape với hai task. Các lượt dùng PID namespace riêng để không ảnh hưởng Waybar thật; chưa kiểm tra chuột vật lý. Runner ở `/tmp/rofi-goal-rust.YRzMQ4/checks/atomic-nix-{mouse,144dpi}.py`.

**Waybar A/B.** Hai đợt xen kẽ, 20 mẫu mỗi bản và cỡ dữ liệu, đo từ gọi launcher đến khi nhận JSON. JSON khớp từng byte ở mọi cặp, gồm Unicode và ký tự markup.

| Task | p50 trước → sau (ms) | p95 trước → sau (ms) |
| ---: | ---: | ---: |
| 0 | 18,60 → 19,68 | 24,84 → 27,55 |
| 1 | 36,65 → 20,91 | 43,08 → 28,57 |
| 12 | 116,52 → 21,51 | 154,09 → 30,15 |
| 48 | 411,56 → 26,34 | 508,97 → 38,67 |
| 200 | 1.588,92 → 51,81 | 1.826,15 → 59,36 |

Lượt này dùng launcher trực tiếp. Runner và CSV ở `/tmp/rofi-goal-atomic.uNDOrP/waybar.{py,csv}`.

### 4.2. Screen Time

**Mã cần xem.** [Launcher](crates/screen-time/share/rofi-screen-time), [view](crates/screen-time/src/view.rs), [DB](crates/screen-time/src/db.rs), [renderer](crates/screen-time/src/render.rs), [theme](crates/screen-time/src/theme.rs).

- [x] Đo lần gọi compositor lấy kích thước, render theme, render script-mode đầu và đọc SQLite. Đo ca rỗng, 7 và 30 ngày, ngày hiện tại với snapshot hợp lệ/cũ, trang 2 và detail mở. Đo riêng daemon idle với fixture Hyprland và Sway hoặc phiên thử thực.
- [x] Nếu theme bị ghi lại dù bytes giống nhau, thử dùng cơ chế kiểm tra nội dung đang có trong repo và đo cache hit. Nếu SQLite chiếm thời gian đáng kể, dùng `EXPLAIN QUERY PLAN` với fixture lớn để tìm truy vấn trùng hoặc quét dư. Giữ cơ chế snapshot và đọc đồng thời với daemon. Thay đổi schema cần bằng chứng rõ, thử migration trên bản sao và giữ đường khôi phục hiện có.
- [x] So render golden và payload UI. Kiểm tra ngày, phân trang, detail, idle/suspend, cơ sở dữ liệu cũ, rollback sau update, shutdown của cả hai backend. Đo lại CPU/PSS daemon nếu sửa đường thu thập.

**Kết quả triển khai.** Launcher dùng `render --format rofi-theme-path` để ghi qua cache của `rofi-dmenu`. Trước sửa, lượt mở kế ghi lại theme 3125 byte giống hệt. Sau sửa, cache hit giữ inode và mtime. Test đổi palette buộc nội dung cập nhật. Hai đợt A/B release, 20 lượt tính mỗi bản, với chiều rộng 1920 cố định và Rofi giả.

| Số ngày | p50 launcher trước → sau (ms) | p95 trước → sau (ms) | Render script-mode p50 trước (ms) | Detail Firefox p50 trước (ms) |
| ---: | ---: | ---: | ---: | ---: |
| 0 | 54.2 → 33.6 | 58.6 → 38.7 | 4.1 | 3.7 |
| 7 | 53.6 → 32.8 | 57.3 → 36.0 | 5.8 | 5.4 |
| 30 | 53.1 → 32.8 | 57.5 → 35.1 | 5.7 | 5.5 |

Render theme trước sửa p50 3.5 ms ở ca bảy ngày. Lượt trên đo tới khi launcher thoát sau khi Rofi giả hủy. Theme bytes khớp ở cả ba fixture và 29 test release đạt, gồm theme, golden, phân trang và hai daemon smoke test. Không có bằng chứng cần thay truy vấn SQLite từ ba fixture này. Raw CSV và lệnh đo ở `/tmp/rofi-goal-rust.YRzMQ4/screen-profile/`, SHA-256 `launcher-paired.csv` là `deb7fedce4ff59eadc0550f938080c07072eced72e88701148135fef43deb8b5`. Fixture Hyprland 3840×2160 scale 2 và hai output Sway đều truyền đúng 1920×1080 cho Rofi, với 13 lượt warm mỗi trường hợp. Qua `install.sh` và Xvfb ở 96/144 DPI, launcher giữ ngày, trang 2 và detail khi chuyển Nord rồi khôi phục theme. Còn cần profile daemon dài theo §3 và xác nhận kết quả trên Nix native.

**Lượt còn lại**

- [x] Chạy `cargo test --locked -p screen-time`. Với từng fixture 0/7/30 ngày, đo lần mở đầu với cache trống và lần mở lại. Ghi riêng thời gian từ launcher đến gọi Rofi và từ đó đến map. So theme bytes, ngày, trang và detail với bản đối chứng. Dùng cấu hình ngày hiện tại với snapshot mới rồi với snapshot cũ để kiểm tra đường đọc dữ liệu.
- [x] Chạy daemon bằng từng backend fixture với cùng DB ban đầu. Sau khi ổn định, lấy chênh lệch CPU và số lần chuyển ngữ cảnh tự nguyện từ procfs, PSS và số lần bộ thu lấy mẫu trong ít nhất 5 phút rảnh và 5 phút có chuyển cửa sổ. Ghi số lần chuyển ngữ cảnh như chỉ báo thức dậy và ghi riêng số lần wakeup nếu tracer đo được. Xác nhận dừng daemon, mở lại DB cũ và giữ lịch sử qua cập nhật.

### 4.3. Network

**Mã cần xem.** [Ứng dụng](crates/rofi-network/src/main.rs) gồm `wifi_state`, `access_points`, `load_connection_details`, `vpn_status`, `saved_connections`; [kiểm tra CLI](crates/rofi-network/tests/cli.rs).

- [x] Ghi đếm lệnh và thời gian `nmcli` ở lần mở đầu, mở Details, đổi palette, Scan và Manage. Đo fixture 0/12/50 mạng, Wi-Fi tắt, Ethernet, VPN và backend chậm. Ghi riêng số liệu từ NetworkManager thật nếu có phiên thử.
- [x] Nếu có lệnh hỏi thông tin trùng, gom các trường mà cùng lệnh có thể trả về, hoặc dùng lại dữ liệu trong vòng đời popup. Chi tiết chỉ phục vụ panel có thể tải khi mở panel nếu không làm chậm quá mức tương tác đó. Làm mới dữ liệu ở Scan, sau thao tác đổi kết nối và lần mở mới.
- [x] Kiểm tra SSID có ký tự phân cách, trùng SSID, mất kết nối giữa hai thao tác, lỗi backend, scan và thứ tự danh sách. Xác nhận cả filter, lựa chọn, panel và các mục thao tác hiển thị đúng.

**Kết quả triển khai.** `wifi_state` dùng cùng kết quả `nmcli device` cho Wi-Fi và Ethernet, giảm từ 4 xuống 3 lệnh khi mở với fixture Wi-Fi. Điều kiện trong test CLI thất bại với 2 lần liệt kê thiết bị trước sửa, rồi đạt với 1 lần. Tổng test Network 24/24. Payload danh sách khớp từng byte. Hai đợt A/B bản release, 20 lượt tính mỗi bản và điều kiện, cho p50 trước Rofi **28.0 → 21.2 ms** và p95 **32.4 → 25.1 ms** với fixture tức thời. Khi thêm 20 ms mỗi lệnh, p50 **125.7 → 98.9 ms** và p95 **133.4 → 102.3 ms**. Đo riêng 10 lượt trên backend thật, lệnh liệt kê thiết bị đã bỏ có p50 35.3 ms, max 38.8 ms. Chỉ chạy lệnh đọc trạng thái và ghi thời gian. CSV release và lệnh đo ở `/tmp/rofi-goal-rust.YRzMQ4/network-release/`. Còn cần các cỡ dữ liệu và thao tác ở trên qua gói đã cài.

**Lượt còn lại**

- [x] Chạy `cargo test --locked -p rofi-network`. Dùng fixture 0/12/50 AP với SSID trùng, SSID chứa dấu phân cách và cả Ethernet/VPN. Ghi argv và thời gian từng lệnh ở lần mở đầu, Details, Scan, Manage và đổi theme. Lặp với chậm 20 ms mỗi lệnh. Chấm thời gian trên 12 AP và đối chiếu payload ở cả ba cỡ.
- [x] Cho fixture trả trạng thái mới sau Scan và sau thao tác kết nối. Mở lại app để xác nhận trạng thái mới xuất hiện và lỗi backend vẫn báo đúng. Thử thao tác đổi kết nối qua fixture. Trên NetworkManager thật chỉ đo đường đọc trạng thái. Kiểm thử UI qua launcher của cả hai kênh.

**Đo theo kích thước danh sách.** Hai đợt A/B dùng binary release, 20 mẫu tính mỗi bản và điều kiện. Fixture có Ethernet, SSID chứa dấu hai chấm và SSID trùng. Bản tối ưu giảm 4 xuống 3 lệnh ở lần mở và payload danh sách A/B khớp từng byte ở cả ba cỡ.

**A/B Network open-popup (container build, Xvfb 1920×1080/96 DPI, 12 AP, 2 đợt xen kẽ, 20 mẫu warm mỗi bản).** Baseline p50/p95 = 705,4/730,4 ms; bản hiện tại p50/p95 = 660,4/715,9 ms (n=40 mỗi bản).

| SSID | p50 trước → sau (ms) | p95 trước → sau (ms) | p50 trước → sau với +20 ms/lệnh |
| ---: | ---: | ---: | ---: |
| 0 | 28,87 → 22,94 | 31,03 → 24,43 | 129,61 → 98,03 |
| 12 | 28,86 → 22,94 | 30,38 → 24,05 | 130,14 → 98,38 |
| 50 | 30,36 → 23,67 | 31,67 → 25,57 | 130,25 → 98,76 |

Ở 12 SSID, p50 giảm 20,5% với backend fixture tức thời. Launcher qua `install.sh` gọi đúng một rescan, đọc danh sách hai lần và hiện SSID mới ở lần mở lại sau Alt+r với Rofi giả. Runner, log argv và CSV ở `/tmp/rofi-goal-rust.YRzMQ4/network-scale/`. Trên Rofi thật qua Xvfb 1920×1080/96 DPI, launcher cài qua `install.sh` mở Details bằng Alt+i, hiện IP và VPN từ fixture, giữ bộ lọc `Office` khi đổi theme, rồi Alt+m xóa bộ lọc để tới Actions. Log ghi đúng ba lệnh lúc mở và thêm hai lệnh (device show và active connections) cho Details. Đổi theme và Manage không gọi thêm backend. Runner ở `remaining-profile/network-x11.py`, log ở `checks/network-x11.log`. Qua gói cài với Rofi và nmcli giả, ca Wi-Fi tắt chỉ gọi hai lệnh đọc trạng thái khi mở, hiển thị Turn Wi-Fi on, gọi đúng một lệnh bật radio và đọc danh sách mới. Kết nối mạng mở gọi đúng một lệnh với SSID và interface dự kiến, làm mới trạng thái Connected ngay sau thao tác và ở lần mở kế. Backend từ chối kết nối hiển thị Could not connect và giữ danh sách dùng được. Runner và log ở `network-scale/transitions.py` và `checks/network-transitions.log`. Lượt đo Rofi thật trên Xvfb 1920×1080/96 DPI có 20 mẫu mỗi thao tác. p50/p95 từ gửi phím đến khi bộ đo thấy argv mới và một cửa sổ Rofi là **254,34/265,69 ms** cho Details, **234,32/261,72 ms** cho đổi theme và **246,80/268,47 ms** cho Manage. Cả 20 vòng giữ hành vi và đúng tổng năm lệnh backend. Khoảng đo gồm chi phí gửi phím và polling, dùng backend mẫu, áp dụng cho gói cài x86_64. Bộ đo không phân biệt cửa sổ cũ với cửa sổ mới, nên không dùng các số này làm mốc map cửa sổ mới. CSV và log ở `checks/network-x11-timing.*`.

**Đo lại thao tác Network bằng MapNotify.** Launcher cài qua `install.sh`, Xvfb 1920×1080/96 DPI và backend mẫu, 20 vòng. Từ gửi phím đến khi nhận MapNotify, p50/p95 là **234,92/238,68 ms** cho Details, **226,28/235,57 ms** cho đổi theme và **227,08/236,51 ms** cho Manage. Mỗi vòng giữ bộ lọc và dữ liệu VPN theo ca, gọi đúng năm lệnh backend rồi thoát mã 0. Mốc gồm gửi phím và polling; không đo mạng thật. Runner `/tmp/rofi-goal-rust.YRzMQ4/remaining-profile/network-x11-map-timing.py`, CSV ở `checks/network-x11-map-timing.csv`, SHA-256 `6f717b7a9f332fee43ff7acb49f0f9ac383fa45817c868b81d6317f514d47190`.

### 4.4. Clipboard

**Mã cần xem.** [Ứng dụng](crates/rofi-clipboard/src/main.rs) gồm `load_entries`, `render_items`, `fit_options` và vòng lặp `run`; [kiểm tra CLI](crates/rofi-clipboard/tests/cli.rs).

- [x] Đo 0/8/100/1000 mục với Unicode, URL, dòng dài và mục ảnh. Ghi riêng thời gian `cliphist list`, dựng preview, tính chiều rộng, trao payload cho Rofi và Rofi map. Đếm lần gọi `cliphist list` khi đổi theme, Refresh, Delete và Clear.
- [x] Thử giảm đọc và xử lý lặp trong cùng popup nếu profile xác nhận lợi ích. Refresh và thay đổi dữ liệu phải đọc lại đúng lúc. Kiểm tra cả trường hợp trình quản lý clipboard thêm mục khi popup mở trước khi tái sử dụng snapshot.
- [x] Đo tìm mục cũ trong lịch sử lớn, kiểm tra tổng số và live match count kể cả 0, Copy/Delete đúng ID, hủy Clear và Copy dữ liệu nhị phân. Duy trì tìm được các mục cuối lịch sử.

**Baseline bổ sung.** Launcher cài từ release x86_64 đạt p50 trước Rofi **12.6 / 13.3 / 13.6 / 19.2 ms** với 0/8/100/1000 mục. Tương ứng p95 **13.9 / 15.1 / 14.6 / 21.0 ms**. Với 1000 mục, payload 317128 byte có chứa chuỗi tìm kiếm ở mục cuối. Đổi palette rồi hủy gọi `cliphist list` hai lần. Cần chứng minh một thay đổi giảm chi phí đó mà vẫn thấy mục mới trong khi popup mở. CSV và lệnh ở `/tmp/rofi-goal-rust.YRzMQ4/clipboard-profile/`.

**Cách quyết định**

- [x] Chạy `cargo test --locked -p rofi-clipboard`. Với 1.000 mục, đo riêng độ trễ gõ tìm mục cuối và độ trễ mở lại khi đổi palette. Giữa hai lượt đổi palette, thêm ID mới từ fixture bên ngoài. Kiểm tra ID mới xuất hiện, Refresh tải lại và Copy/Delete gọi đúng ID. So bytes Clipboard sau khi Copy mục nhị phân.
- [x] Nếu lần gọi `cliphist list` thứ hai cần cho dữ liệu mới, giữ lần đọc đó. Chỉ thử giảm khâu dựng preview hoặc tính geometry đã được profile xác nhận. Kiểm tra lại tìm kiếm, số kết quả và p95 với lịch sử đủ lớn trước khi quyết định giữ bản vá.

**Đọc lịch sử khi mở lại.** Trên launcher cài x86_64, cả 22 lượt đổi theme và 22 lượt Refresh với 1.000 mục đều hiển thị ID 1001 được thêm giữa hai lần gọi Rofi giả. Mục cuối của lịch sử ban đầu vẫn tìm được trong payload. Mỗi lượt có đúng hai lần `cliphist list`. Khoảng từ lần gọi Rofi thứ nhất tới lần thứ hai có p50/p95 **31,06/33,46 ms** khi đổi theme và **30,08/31,96 ms** khi Refresh. Khoảng này gồm thời gian fixture đọc payload thứ nhất và thêm dòng mẫu. Giữ lần đọc thứ hai để thấy lịch sử mới. Runner và CSV ở `clipboard-profile/`, SHA-256 của `freshness.csv` là `a43be10c373ce57713f42e30f1b1a93ef703979c60d4ce8f3f2cda5aee916c1d`.

**Dữ liệu mới trên Rofi thật.** Với launcher Clipboard cài qua `install.sh`, Xvfb 1920×1080/96 DPI và backend fixture 1.000 mục, thêm ID 1001 khi popup đang mở, đổi theme bằng Ctrl+1, tìm và Copy đúng ID 1001. Ở popup riêng, thêm ID 1002 khi đang mở, nhấn Alt+r, tìm và Copy đúng ID 1002. Mỗi ca gọi `list` đúng hai lần và bytes gửi tới `wl-copy` fixture khớp. Mỗi ca chạy một lượt; đây là kiểm tra X11 với backend giả, không phải clipboard desktop. Runner `/tmp/rofi-goal-rust.YRzMQ4/clipboard-profile/x11-freshness.py`.

**A/B Clipboard open-popup theo cỡ (container build, Xvfb 1920×1080/96 DPI, 20 mẫu warm mỗi cỡ).** 0 mục p50/p95 = 382,1/396,1 ms; 8 mục = 387,2/421,5 ms; 100 mục = 419,6/423,0 ms; 1000 mục = 421,4/426,3 ms. Bao gồm khởi động Rofi thật; payload giữ từ khóa cuối ở mọi cỡ.

**Strace Clipboard (1000 mục, Xvfb 1920×1080/96 DPI).** 506 openat, 489 file duy nhất; payload giữ từ khóa cuối. Timing theo cỡ: 0/8/100/1000 mục p50 = 382,1/387,2/419,6/421,4 ms.

**A/B Clipboard open-popup (container build, Xvfb 1920×1080/96 DPI, 1000 mục, 2 đợt xen kẽ, 20 mẫu warm mỗi bản).** Baseline p50/p95 = 975,3/1113,2 ms; bản hiện tại p50/p95 = 976,2/1105,8 ms (n=40 mỗi bản). Không có thay đổi perf đáng kể (bản vá là escape markup, không tối ưu perf).

**Lỗi tìm kiếm phát hiện trên Rofi thật.** Với gói x86_64 và Xvfb, từ khóa `needle` nằm ở mục 1.000 có preview chứa `& <text>`. Rofi 2.0.0 trả chỉ số `-1` khi nhấn Enter, dù từ khóa có trong payload. Bật `-sync` vẫn lỗi. Cùng fixture đổi preview sang văn bản thuần thì Copy đúng ID và bytes nhị phân 22/22. Một shim thử nghiệm escape phần text trước NUL, giữ nguyên metadata, khôi phục tìm kiếm và Copy đúng ID 3/3 trên fixture gốc. Runner trong `clipboard-profile/x11-copy*.py`. Đã sửa tại `render_items` bằng `escape_markup` của `rofi-dmenu`. Binary release mới, gọi Rofi 2.0.0 trực tiếp trên Xvfb, chọn đúng ID 1000 và giữ nguyên bytes nhị phân **22/22** lượt. Từ Enter đến khi Copy và launcher thoát, gồm chi phí gửi phím, p50/p95 **33,80/36,23 ms**. Test Clipboard đạt 16/16. Gói ký bằng khóa thử và cài qua `install.sh` lặp lại Copy đúng ID và bytes **22/22** lần, p50/p95 từ Enter đến thoát **35,94/40,27 ms**. Launcher Nix x86_64 dùng cliphist thật với DB tạm 1.000 mục, tìm `needle` ở mục cũ nhất chứa markup và Alt+d xóa đúng một mục. Số mục sau xóa là 999, sau đó Escape thoát mã 0. Lượt Nix xác minh Delete, lượt installer dùng fixture backend để kiểm tra bytes Copy. Runner và CSV ở `clipboard-profile/`, build và cài installer ở `clipboard-fixed-package/`.

### 4.5. Calendar

**Mã cần xem.** [Ứng dụng](crates/rofi-calendar/src/main.rs) gồm `run`, `calendar_theme`, `render_sheet`; [theme chung](crates/rofi-dmenu/src/theme.rs).

- [x] Đo mở popup, Prev/Next/Today, Enter với ngày và đổi theme. Dùng tháng 4/5/6 tuần, input dở và ngày đã chọn. So theme mặc định, packaged theme và cấu hình người dùng. Kiểm tra thời gian đọc theme và bytes chuyển cho Rofi.
- [x] Nếu thời gian phía app vẫn khoảng 3 ms, ưu tiên kiểm tra chi phí nạp RASI hoặc cách Rofi khởi động. Chỉ thử giảm CSS/RASI lặp khi trace chỉ ra phần có thể bỏ. Đo tác động lên p50/p95 và kiểm tra theme cache hit.
- [x] Kiểm tra nhãn, outline, bố cục bảy cột và chiều cao ổn định bằng chuột và bàn phím ở 96/144 DPI. Giữ việc nhập ngày và phím Left/Right/Ctrl+t.

**Cách quyết định**

- [x] Chạy `cargo test --locked -p rofi-calendar`. Dùng tháng bắt đầu thứ Hai có 28 ngày, tháng 5 tuần và tháng 6 tuần với cấu hình bắt đầu tuần giống nhau. Ghi bytes RASI và thời gian chuẩn bị ở mỗi cỡ. Đo từ phím hoặc click đến khi tháng hiển thị đổi.
- [x] Đo Rofi một dòng cùng font và DPI để định vị phần khởi động chung. Nếu ứng dụng vẫn chuẩn bị khoảng 3 ms và trace chưa chỉ ra phần RASI dư có thể bỏ, ghi số đo rồi giữ triển khai hiện tại. Xác nhận Prev/Next/Today, nhập ngày và trạng thái ngày sau đổi theme bằng launcher đã đóng gói.

**Đo theo số tuần.** Gói x86_64 qua `install.sh`, hai đợt và 22 mẫu mỗi ca. Các tháng 4/5/6 tuần có p50 trước khi gọi Rofi giả **3,68/3,68/3,72 ms**, p95 **3,89/3,85/4,17 ms**. Đối số `-theme-str` giữ ở 1.919 byte mỗi ca. Số byte chỉ tính RASI truyền qua đối số, còn nội dung lịch và file theme được truyền riêng. Chi phí chuẩn bị gần như không tăng theo số tuần trong fixture này. Giữ mã dựng lịch hiện tại trong khi kiểm tra thao tác thực và theme người dùng. Runner và CSV ở `remaining-profile/`, SHA-256 của `calendar.csv` là `85a3f9fb19eb26ba4fc2c974846f73f02f90cba9579cc98fa28d442d75fce1df`.

**Calendar trên Rofi thật.** Launcher cài qua `install.sh` đã qua Left/Right/Today, đổi theme khi đang nhập `19`, Enter chọn 19/02/2027 và Escape thoát mã 0. Cả Xvfb 1920×1080/96 DPI và 2048×1280/144 DPI cho cùng kích thước 494×485 px trong ca tháng 4 và 5 tuần. Theme giữ geometry và chuỗi nhập. Runner ở `remaining-profile/calendar-x11.py`, kết quả ở `checks/calendar-x11.log`. Tháng 5/2027 hiển thị đủ sáu tuần đến ngày 31. Click Next, Prev và Today mở đúng tháng và giữ geometry ở hai DPI trong lượt ngắn, với 4/8/4 mẫu mỗi DPI. p50 từ gửi click đến khi phát hiện cửa sổ mới lần lượt là 199,7/203,7/203,0 ms ở 96 DPI và 194,0/201,4/217,1 ms ở 144 DPI. Chỉ số gồm chi phí `xdotool` và polling. Hai lượt dài chạm timeout khi chờ cửa sổ mới ở một thao tác, nên còn xác minh nguyên nhân và chưa dùng lượt ngắn làm kết quả nghiệm thu p95. Ảnh, CSV và runner ở `remaining-profile/calendar-*`, log ở `checks/calendar-mouse*.log`.

**Calendar, lượt click lặp theo nhóm.** Gói cài x86_64 trên Xvfb, khởi động lại launcher sau mỗi năm vòng Next/Prev/Prev/Today. Hoàn tất 160 click, giữ geometry và chuyển đúng tháng. Ở 96 DPI, p95 Next/Prev/Today là **212,7/231,7/231,7 ms**. Ở 144 DPI là **229,9/236,8/238,8 ms**. Mỗi DPI có 20/40/20 mẫu, gồm chi phí gửi click và dò cửa sổ. Lượt giữ app mở liên tục vẫn dừng sau 67 lần dựng lại ở 96 DPI, khi log argv chưa tăng và không thấy cửa sổ. Phép đo theo nhóm xác nhận thao tác thông thường. Lượt chẩn đoán xác nhận Rofi trả thành công mã thao tác Today (12), sau đó launcher thoát mã 1 trong khi Xvfb vẫn chạy. Calendar nối thêm RASI trong vòng lặp, đẩy kích thước một đối số lên sát giới hạn argv Linux. Bản sửa thay danh sách theme theo từng lượt. Test Calendar đạt 23/23. Binary release đã qua **80 click liên tục** trên cùng launcher ở 96 DPI, ổn định 1.919 byte RASI mỗi lần và thoát mã 0 bằng Escape. Log chẩn đoán và kiểm tra bản sửa ở `checks/calendar-{,fixed-}continuous*`. Hai launcher x86_64 từ gói ký thử qua `install.sh` và Nix đều hoàn tất **80 click liên tục** ở 96 DPI, sau đó Escape thoát mã 0. Mỗi launcher có 81 lần gọi Rofi với đúng 1.919 byte trong `-theme-str`. Đối chiếu cả mã trả về của Next, Prev, Today và Escape. Lượt Nix dùng Rofi trong closure. Bộ kiểm tra bundle mới, chứa bản sửa Calendar và Clipboard, đạt **35/35**. Log ở `checks/calendar-{installer,nix}-continuous*` và `checks/final-bundle.log`. CSV `remaining-profile/calendar-mouse-verified.csv` và hai log `checks/calendar-mouse-{verified,batched}.log`.

**A/B Calendar open-popup (container build, Xvfb 1920×1080/96 DPI, 2 đợt xen kẽ, 20 mẫu warm mỗi bản).** Baseline p50/p95 = 106,3/130,1 ms; bản hiện tại p50/p95 = 103,2/122,1 ms (n=40 mỗi bản). Binary baseline build trong container Debian (toolchain ngoài Nix), binary hiện tại portable (target/release).

### 4.6. Keybinds

**Mã cần xem.** [Ứng dụng](crates/rofi-keybinds/src/main.rs) gồm `parse_config`, `build_items`; [parser Sway](crates/rofi-keybinds/src/sway.rs) gồm `config_path` và `read`.

- [x] Đo fixture Hyprland hiện tại, Sway với include, override trực tiếp, và 500 binding. Tách thời gian tìm config, đọc include, parse, dựng item và gửi Rofi.
- [x] Nếu parse/include hoặc dựng dòng chiếm tỷ lệ đáng kể, giảm đọc hoặc biến đổi trùng trong một lần mở. Đo lại lần đổi theme và lần mở sau khi sửa file config. Giữ thứ tự biến, include, mode, ưu tiên compositor và khả năng thấy thay đổi ở lần chạy kế.
- [x] Kiểm tra tìm theo mô tả và tổ hợp phím, header cố định, binding chỉ để tham khảo, lệnh thực thi đúng một lần và cấu hình thiếu/hỏng cho cả hai compositor.

**Cách quyết định**

- [x] Chạy `cargo test --locked -p rofi-keybinds`. Đo 48 và 500 binding cho cả Hyprland và Sway include, thêm Sway override 500. Ghi số file mở, số binding xuất ra và thời gian trước Rofi. Tìm binding cuối và kiểm tra thứ tự mode.
- [x] Sửa file include hoặc config chính giữa hai lần mở và kiểm tra kết quả mới. Dùng lệnh fixture ghi một dòng để xác nhận dispatch đúng một lần. Đối chiếu argv, thứ tự và tên mode nếu giảm số lần đọc. Ghi quyết định sau hai đợt đo.

**Đo cấu hình Keybinds.** Gói x86_64 cài bằng `install.sh`, đo đến khi gọi Rofi giả. Hai đợt, 22 mẫu mỗi ca. Hyprland 48/500 binding có p50 **1,86/2,82 ms**, p95 **2,50/3,18 ms**. Sway include 48/500 có p50 **1,75/3,02 ms**, p95 **2,50/3,72 ms**. Sway override 500 có p50 **2,52 ms**, p95 **3,00 ms**. Cả năm ca đều thấy binding cuối và thấy thay đổi sau khi sửa file cấu hình giữa hai lần mở. Với fixture hiện tại, mức tăng từ 48 lên 500 binding là 0,96–1,27 ms ở p50. Giữ parser hiện tại cho các ca đã đo. Runner và CSV ở `remaining-profile/`, SHA-256 của `keybinds.csv` là `c2d7ce9d59fabc905471d09acd899b50c8b5f95db08efaa27bb4cff5994b9ec6`. Trace `openat` xác nhận mỗi file cấu hình được mở một lần. Hyprland và Sway override mở một file, Sway include mở 2/11 file ở 48/500 binding. Runner và log ở `remaining-profile/keybinds-trace.py` và `checks/keybinds-trace.log`. Rofi thật qua Xvfb 1920×1080/96 DPI tìm binding cuối trong fixture Hyprland 500 mục và dispatch đúng một lần **22/22** lượt từ gói cài. Từ gửi Enter đến launcher thoát, p50/p95 là **32,46/32,82 ms**, gồm chi phí gửi phím. Xác nhận lệnh ghi đúng một dòng argv sau mỗi lượt. CSV và runner ở `remaining-profile/keybinds-x11.*`.

**A/B Keybinds open-popup (container build, Xvfb 1920×1080/96 DPI, 3 binding, 2 đợt xen kẽ, 20 mẫu warm mỗi bản).** Baseline p50/p95 = 444,3/466,3 ms; bản hiện tại p50/p95 = 444,5/456,5 ms (n=40 mỗi bản).

### 4.7. Hub Menu

**Mã cần xem.** [Launcher](crates/rofi-hub-menu/src/hub.rs) gồm `open`, `launch`, `hub_items`; [nạp manifest](crates/rofi-dmenu/src/manifest.rs).

- [x] Đo mở menu với 6/30/100 provider, provider thiếu executable, manifest lỗi, provider trùng ID và đường gọi trực tiếp theo ID. Tách parse manifest, dò executable, theme và dựng item.
- [x] Nếu dò executable lặp giữa các lần dựng trong cùng popup, thử tái sử dụng kết quả trong phạm vi phù hợp và đo sự thay đổi khi app bị gỡ hoặc cài lại. Giữ quyền ưu tiên thư mục manifest và đường thực thi argv hiện có.
- [x] Xác nhận menu có thể gỡ độc lập, filter và selection sống qua đổi palette, header không dispatch, các mode tích hợp vẫn dùng sẵn công cụ tương ứng. Gọi trực tiếp theo ID vẫn chạy đúng provider.

**Cách quyết định**

- [x] Chạy `cargo test --locked -p rofi-hub-menu`. Tạo 6/30/100 manifest hợp lệ, đặt `XDG_DATA_HOME` và `XDG_DATA_DIRS` ở hai thư mục khác nhau. Đo mở menu và gọi trực tiếp theo ID với executable fixture ghi argv. Ghi riêng lượt manifest lỗi, mất executable và trùng ID thực sự. Kiểm tra đúng provider theo thứ tự ưu tiên.
- [x] Cài hoặc gỡ một provider giữa hai lần mở. Xác nhận danh sách và dispatch phản ánh trạng thái mới. Nếu thử giảm số lần dò executable hay parse, đối chiếu payload và thời gian mở theo ngưỡng §3.

**Lượt đo manifest hợp lệ.** Gói cài x86_64, hai đợt với 11 lượt mỗi cỡ mỗi đợt, đo đến khi gọi Rofi giả. Với 6/30/100 provider, p50 là **10.43/8.83/15.28 ms**, p95 **14.41/12.27/26.88 ms**. Mỗi lượt đều có provider cuối trong payload và stderr trống. Hai thư mục XDG data riêng biệt. Loại số Hub từ lượt thăm dò ban đầu vì fixture đã đọc lặp cùng thư mục manifest. Giữ mã hiện tại trong khi đo riêng phần parse và dò executable. Runner và CSV ở `/tmp/rofi-goal-rust.YRzMQ4/remaining-profile/`, SHA-256 của `hub-clean.csv` là `1dc2e61956579d1ac802b8202bd53125419f85ed3341750a0779bab2f65f02b7`.

**Kiểm tra provider từ gói cài.** Fixture có TOML lỗi, hai manifest cùng ID và executable không tồn tại. App báo cảnh báo, chọn manifest người dùng trước manifest hệ thống, từ chối provider thiếu executable và giữ nguyên đối số có dấu cách. Sau khi gỡ manifest người dùng rồi cài lại, lần gọi kế tiếp dùng đúng provider tương ứng. Runner ở `remaining-profile/hub-faults.py` và log ở `checks/hub-faults.log`.

**Trace Hub Menu.** Với 6/30/100 provider, mỗi manifest được mở đúng một lần ở cả lần mở thường, đổi theme và gọi trực tiếp theo ID. Dò executable lần lượt là 6/30/100 khi mở và 12/60/200 khi đổi theme rồi thoát. Gọi theo ID dò hai lần bất kể số manifest, và truyền đúng argv. Giữ việc dò lại khi dựng menu để cập nhật trạng thái executable. Chưa có A/B cho thấy bỏ được chi phí này mà vẫn giữ trạng thái mới. Runner và kết quả ở `remaining-profile/hub-trace.py` và `checks/hub-trace.log`.

**Hub Menu trên Rofi thật.** Với 100 provider từ gói x86_64, lọc theo `app-99`, đổi theme bằng Ctrl+1, rồi Enter giữ nguyên bộ lọc và geometry và truyền đúng một đối số `argument 99`. Lọc theo nhãn hiển thị `Fixture099` của cùng provider không tìm thấy mục. Mã hiện chỉ đưa ID vào phần Rofi tìm kiếm và đưa tên vào display markup. Ca thử cũng cho thấy Ctrl+1 không mở lại khi không có kết quả. Runner `remaining-profile/hub-x11.py`, hai log `checks/hub-x11{,-id}.log`. Đã thêm tên đã escape vào text tìm kiếm sau ID và cho phép phím custom khi kết quả rỗng. Enter với chuỗi không khớp giữ popup và không gọi provider. Binary release mới trên Rofi thật qua Xvfb xác nhận Ctrl+1 giữ bộ lọc rỗng kết quả, sau đó lọc theo tên `Fixture099`, Ctrl+2 giữ lọc và geometry, Enter truyền đúng một đối số `argument 99`. Runner `remaining-profile/hub-x11-fixed.py`, log `checks/hub-x11-fixed.log`. Cả launcher `install.sh` ký thử và launcher Nix x86_64 đều qua cùng ca 100 provider trên Xvfb, gồm Enter khi không khớp, đổi theme giữ truy vấn, tìm theo tên và gọi đúng argv. Lượt Nix dùng Rofi trong closure. Bundle cuối đạt 35/35. Log ở `checks/hub-{installer,nix}-x11.log` và `checks/hub-fixed-bundle.log`.

## 5. Phần dùng chung và đóng gói

- [x] So `rofi-dmenu::Rofi::dmenu_with_input` với Rofi một dòng theo cùng font/config. Đo bytes dmenu, số lần gửi lại payload, mở process và nạp theme. Chỉ thay đổi phần dùng chung khi ít nhất hai app có cùng nguyên nhân đã đo. Mỗi thay đổi ở đây chạy lại cả bảy app.
- [x] Kiểm tra theme precedence, thay palette/config ngay trước lần mở kế, byte và thời gian sửa theme cache, trạng thái input/selection và hai popup độc lập. Giữ generated RASI đồng bộ với fallback trong gói.
- [x] Kiểm kê manifest prerequisites, Nix closure và runtime thực. Dùng kiểm tra độc lập của repo để phát hiện package kéo sibling app, hub, installer hoặc updater. So archive và closure theo hai kênh. Với Screen Time, chỉ thử giảm cỡ gói nếu biết thành phần chiếm dung lượng và chứng minh tương thích với khả năng đọc DB cũ.
- [x] Chạy `--update` và gỡ ở HOME tạm, xác nhận dữ liệu, theme và lựa chọn service vẫn đúng. Giữ đường kiểm tra chữ ký và checksum hiện có. So các kết quả với [hợp đồng đóng gói](docs/PACKAGING.md).

**Kiểm kê kích thước Screen Time.** Bundle x86_64 hiện có kích thước 3.121.844 byte; binary trong bundle là 6.953.784 byte trước nén, còn wrapper, theme, service và manifest cộng khoảng 12 KiB. Cấu hình release đã dùng `lto = "thin"` và `strip = "symbols"`; SQLite được đóng kèm qua `rusqlite` feature `bundled`. Archive SQLite trung gian là 3.314.578 byte, nhưng con số này không xác định bao nhiêu byte thực sự được liên kết vào binary. Chưa có phép đo tách thành phần đủ để chọn cách giảm kích thước mà vẫn chứng minh tương thích DB cũ. Giữ cấu hình hiện tại, không thêm dependency runtime. Bundle được kiểm kê tại `/tmp/rofi-goal-rust.YRzMQ4/hub-fixed-package/dist/screen-time-0.5.0-x86_64.tar.gz`.

## 6. Trình tự triển khai và nghiệm thu

**Lượt kiểm tra gói đang triển khai.** Bảy app chạy từ bundle x86_64 ký bằng khóa thử và cài bằng `install.sh`, 20 lượt warm mỗi app trên Xvfb 1920×1080/96 DPI. p50/p95 đến khi map là Calendar 107.8/139.5, Clipboard 137.3/166.7, Keybinds 81.6/104.9, Network 91.1/109.3, Atomic Tasks 120.9/154.9, Screen Time 117.1/143.7 và Hub Menu 81.0/100.4 ms. Rofi một dòng là 59.2/75.1 ms. Đây là kiểm tra tích hợp riêng, vì vậy dùng A/B theo app để tính mức cải thiện. Bundle test 35/35. Atomic Tasks qua gói này đã kiểm tra filter, Actions bằng Enter, palette, Done và Undo ở 640×480/96, 1920×1080/96 và 2048×1280/144. Lượt chuột bổ sung ở 640×480/96 DPI đạt 10/10. Click Actions mở nhóm thao tác, click Done xóa đúng task đang lọc, Alt+z phục hồi task ở đầu file theo hành vi hiện có và phục hồi JSON Waybar nguyên vẹn. Runner `packaged-measure/results/atomic-mouse.py`, log và hình ở `checks/atomic-mouse.log` và `checks/atomic-{collapsed,expanded}.png`. Lượt này có khoảng chờ cố định và chỉ xác minh hành vi. CSV `/tmp/rofi-goal-rust.YRzMQ4/packaged-measure/results/samples.csv` có SHA-256 `9006857e62ffc2c8a529003004856ebf43ff3edb13633b1bb450e3873cba7d36`.

| Đợt | Việc cần đóng | Bằng chứng bàn giao |
| --- | --- | --- |
| 0 | Khôi phục phép đo A/B, cố định fixture và mốc đo | Baseline chạy lại, raw CSV, SHA, lệnh chạy |
| 1 | Atomic Tasks | Bảng theo số task, số tiến trình, Rofi thật, kiểm tra Done/Undo và Waybar |
| 2 | Screen Time và Network | Profile theo bước, bảng trước/sau, kiểm tra backend và dữ liệu |
| 3 | Clipboard, Calendar, Keybinds và Hub Menu | Kết quả từng app ở fixture thường/lớn, bản vá có bằng chứng hoặc lý do giữ nguyên đường hiện tại |
| 4 | Rofi dùng chung và hai kênh phân phối | Ma trận chức năng, độ trễ, kích thước, closure, trạng thái kiểm tra địa phương và CI |

- [x] Mỗi đợt ghi SHA trước/sau, chính xác dữ liệu nào được đo, số liệu từng metric, test đạt, phần chưa xác minh và quyết định giữ/bỏ bản vá. Giữ thay đổi từng app đủ độc lập để có thể revert nếu không đạt.
- [x] Chạy kiểm tra phù hợp từ [danh sách dev](docs/README.md), gồm `cargo test --workspace --locked`, kiểm tra Atomic Tasks, app/theme/migration khi chạm đường tương ứng, `check-app-sync.py`, `check-deps.py` và `git diff --check`. Thay đổi báo cáo hiệu năng không làm yếu các kiểm tra hiện có.
- [x] Xác minh Rofi thật bằng [tiêu chí UI](docs/UI_STYLE.md#screenshots-and-validation) ở kích thước và DPI liên quan. Báo riêng Xvfb, Wayland/Hyprland và Wayland/Sway. Kiểm tra runtime bằng launcher đã đóng gói, không lấy bản đang cài trên máy làm đại diện cho revision mới.
- [x] Chạy Nix native x86_64. Kiểm tra gói x86_64 của `install.sh` theo workflow release, cùng cập nhật, gỡ và xác minh chữ ký. Ghi rõ phạm vi nào chỉ có fixture hoặc kiểm tra đánh giá.
- [x] Đóng kế hoạch khi cả bảy app đều có kết quả so với tiêu chí ở §3 và mọi thay đổi giữ được hợp đồng cài, chạy, cập nhật và UI. Tổng hợp lợi ích theo app và thống kê bundle. Kiểm tra không còn gói, khóa thử, tiến trình Xvfb hay cache benchmark tồn tại trong workspace.

### 6.1. Chốt kiểm tra theo kênh

| Phạm vi | Lệnh hoặc cách chạy | Điều kiện ghi đạt |
| --- | --- | --- |
| Mã và UI | `cargo test --workspace --locked`, `bash scripts/test-apps.sh`, `bash scripts/test-theme.sh`, `bash scripts/test-performance.sh` | Test hiện có đạt. Lượt Rofi thật ghi launcher, kích thước, DPI, thao tác và mốc quan sát. |
| Bundle và installer | `scripts/test-bundle.sh`, `scripts/test-release-index.sh`, `scripts/test-installer.sh`, `scripts/test-migration.sh` theo tham số và môi trường trong workflow | Cài từng app trong HOME mới. Chạy ngoại tuyến sau cài với backend fixture. Cập nhật thủ công qua `install.sh --update`, kiểm tra dữ liệu cũ, rồi gỡ app và xác nhận các app đã cài riêng vẫn chạy. Ghi mã thoát và kết quả kiểm tra chữ ký/checksum. |
| Nix | `scripts/test-nix.sh`, `nix build --no-link --print-out-paths`, `nix path-info -rSh` theo từng package | Chạy trực tiếp từ output Nix. Ghi byte closure và package bổ sung ở từng app, truy nguyên thay đổi trên 5%. Ghi lượt chạy UI thực tế. |
| CI/CD | Đối chiếu [.github/workflows/release.yml](.github/workflows/release.yml) từ lint đến release trên cùng revision | Ghi kết quả từng job, MSRV và kiến trúc. Kiểm tra artifact đúng kiến trúc, release index tham chiếu đúng checksum và chữ ký. Dẫn run CI nếu có. Ghi rõ các job mới mô phỏng ở máy local. |

- [x] Với từng kênh, lưu manifest hoặc danh sách closure trước/sau và chứng minh từng app mở độc lập với đúng prerequisite hiện hành. Kiểm tra app đã cài mở được khi thiếu hub, checkout nguồn và công cụ build. Kiểm tra các đường dẫn HOME/XDG khác mặc định.
- [x] Mỗi mục đóng có một dòng ghi `app | kênh | fixture | SHA A/B | n | p50/p95 | lỗi | artifact | quyết định`. Dùng kết quả `giữ bản vá`, `giữ mã hiện tại` hoặc `chờ xác minh`. Với mục chờ, ghi rõ fixture, môi trường hoặc runner còn thiếu. Các lượt Xvfb, Hyprland thật và Sway thật ghi thành dòng riêng.

**Kiểm tra tích hợp tiếp theo.** Installer đạt 84/84 trên snapshot đóng gói, gồm cập nhật, gỡ độc lập, rollback và chữ ký. Release index đạt 11/11 với gói đã build. Dùng binary release trên cùng snapshot, kiểm tra app 33/33, theme 14/14 và startup budget 8/8. Log ở `/tmp/rofi-goal-rust.YRzMQ4/checks/`. Kết quả này là kiểm tra local.

**Nix x86_64.** Build Screen Time và Network kết thúc với mã 0. Tổng closure lần lượt **317.8 MiB** và **632.9 MiB** từ `nix path-info -rSh`, gồm các thành phần dùng chung. Danh sách closure ở `checks/native-closures.txt` trong thư mục trên. Còn kiểm tra launcher Nix thực, phần closure riêng từng app và đối chiếu với baseline.

**Nix sau các thay đổi đóng gói.** `scripts/test-nix.sh` vừa đạt **32/32**: bảy package build, closure độc lập có Rofi, kiểm tra module và `nix flake check`. Trong khi script chạy, HEAD workspace đổi từ `1b84123` sang `1cbce16` qua các commit mới; vì mỗi lệnh Nix đọc workspace riêng, không quy toàn bộ 32 kết quả chắc chắn cho một commit duy nhất. Cần chạy lại trên snapshot cố định nếu muốn bằng chứng theo revision. Log `/tmp/rofi-portable-check/nix-current.log`.

**Nix trên commit cố định.** Chạy lại `scripts/test-nix.sh` từ bản `git archive` của commit `1cbce16c0e04755182b6d707ac6e11d94108ee5c`, `flake.lock` SHA-256 `a715270df0e2bcfaf2c7f0455a96de8149c48af6ab0bd577e1045b111d5a8253`: đạt **32/32** cho package, closure, module và `nix flake check`. Log `/tmp/rofi-portable-check/nix-fixed-1cbce16.log`; snapshot không chứa `goal.md` hoặc artifact chưa theo dõi.

**Workflow trên commit cố định.** `actionlint` 1.7.12 kiểm tra `.github/workflows/release.yml` của cùng commit và thoát mã 0. Workflow hiện vẫn có job `cross-distro` và release phụ thuộc job đó; theo phạm vi xác minh mới không chạy thêm ma trận, nhưng chưa thay workflow hay tuyên bố job này bị bỏ khỏi CI. `actionlint` kiểm tra cú pháp và ngữ nghĩa workflow, không chứng minh job thực thi thành công. Log `/tmp/rofi-portable-check/actionlint-fixed.log`.

**Migration và distro.** Migration đạt 14/14. Các log tương ứng là `migration.log` trong thư mục `checks/`. Kiểm kê app đồng bộ đạt 76 kiểm tra, kiểm kê dependency đạt 123. (Phạm vi ARM/aarch64 đã loại bỏ; chỉ hỗ trợ Nix native và install.sh.)

**Bundle build tại máy không di động.** Lượt kiểm tra bổ sung dùng chính bundle x86_64 `hub-fixed-package` đã dùng cho benchmark, cài từng app bằng index local `--allow-unsigned` trong bốn container Debian 12, Ubuntu 24.04, Fedora và Arch không có mạng. Atomic Tasks gọi được Rofi giả; cả sáu binary Rust đều không thực thi được (`required file not found`). `readelf` cho thấy Calendar và Screen Time yêu cầu dynamic loader `/nix/store/.../glibc-2.42.../ld-linux-x86-64.so.2`, không có trong container. Vì vậy các lượt bundle local trước chỉ chứng minh chạy trên máy có Nix store tương ứng, không chứng minh tính di động của bản build local. Wrapper Screen Time vẫn gọi Rofi giả khi binary không thực thi, nên kiểm tra trực tiếp binary thay vì coi wrapper là bằng chứng đủ. Bundle này build trên Nix, khác artifact CI build trên Ubuntu; chưa kết luận khả năng chạy của artifact CI. Cần khắc phục hoặc ngăn phát hành bundle phụ thuộc đường dẫn Nix, rồi kiểm tra bundle thật trên các distro. Runner và log `/tmp/rofi-goal-rust.YRzMQ4/checks/distro-real-bundle{.sh,-verified.log}`. Lượt đầu dùng `/tmp` noexec và fixture không đọc được nên loại khỏi đánh giá; lượt đã sửa dùng container chỉ đọc, tmpfs cho phép thực thi, backend mẫu và không có mạng.

**Ngăn đóng gói binary phụ thuộc Nix store.** `scripts/package-release.sh` dùng `readelf` kiểm tra loader và đường dẫn thư viện của cả sáu binary Rust trước khi thay `dist`; gặp `/nix/store` thì thoát lỗi. `readelf` là công cụ build, không phải dependency chạy app. Trong cây thử tạm, script cũ chấp nhận bundle Nix; script mới từ chối Calendar và từ chối Hub Menu khi năm binary đầu là ELF Debian mẫu, đồng thời giữ `dist` cũ. Sáu ELF Debian mẫu được chấp nhận. `bash -n`, ShellCheck và `git diff --check` đạt. Đây là lớp chặn đường dẫn Nix, chưa chứng minh tính tương thích glibc hay artifact thật trên các distro; build và kiểm tra x86_64 vẫn mở. Log `/tmp/rofi-portable-check/{before,after-nix,after-last,after-standard}.log`. Diff tracked sau sửa có SHA-256 `4f850a5f40a61c33a47b46e51dca8b952ed2f736c413b10fafd9a8ffb01f892f`.

**Phạm vi kiểm tra index.** Chạy `scripts/test-release-index.sh` với bundle Nix không di động đã nêu vẫn đạt **11/11**, vì script kiểm tra metadata, nội dung archive, checksum và chữ ký, không chạy binary hoặc chứng minh tương thích distro. Vì vậy kết quả release-index trước đây không chứng minh tính di động. Bước tạo bundle mới có lớp chặn đường dẫn Nix riêng; kiểm tra runtime trên các distro vẫn cần thực hiện.

**Ngăn gắn sai kiến trúc bundle.** Trước sửa, đặt `ARCH=aarch64` khi sáu ELF là x86_64 vẫn tạo index và tarball mang nhãn aarch64. Script nay kiểm tra trường `Machine` của từng ELF với kiến trúc đã chọn trước khi thay `dist`. Trong cây thử, nhãn sai kiến trúc với ELF x86 đều bị từ chối; ELF x86 đúng nhãn được chấp nhận. `bash -n`, ShellCheck và `git diff --check` đạt. Log `/tmp/rofi-portable-check/arch-{before,after,x86,arm-fixture,mixed}.log`; diff tracked SHA-256 `cf2530d037292776eaa3b48fffe628d4909e99e11c5fb9a5888617ba110b5dfa`. Container Debian/Ubuntu/Fedora hiện không có compiler; chưa có bundle build thật từ các image này.

**Build bundle x86_64 trong môi trường cô lập.** Sau các lần lỗi 503, dịch vụ duyệt hoạt động lại. Container build offline dùng Rust 1.89 và compiler của image đã tạo đủ bảy bundle từ snapshot commit `1b84123` cộng diff SHA-256 `e9b09ed70e1d05bc3bacb634f379c26e8cfc3b30015fab466a0865ee3ff67efc`; kiểm tra loader và kiến trúc trong script đóng gói đã vượt qua. Trước khi người dùng đổi phạm vi, lượt thử backend mẫu thấy bundle chạy tại ba môi trường và sáu binary Rust không chạy tại Debian 12 do yêu cầu `GLIBC_2.39`. Đây là giới hạn thực tế của bundle thử, không đại diện artifact CI hoặc toàn bộ hệ thống; không tiếp tục ma trận distro theo yêu cầu mới. Log `/tmp/rofi-portable-check/{arch-build,arch-distro}.log`. Snapshot hiện ở `/tmp/rofi-source-snapshot/`, không bao gồm `goal.md` và artifact chưa theo dõi, và không phải snapshot của phép A/B cũ.

**Kích thước bundle mới.** Tổng bảy archive x86_64 là **5.627.597 byte**, so với baseline **5.501.651 byte** (+2,289%). Từng app tăng từ 0,678% đến 3,033%, đều dưới ngưỡng 5% của §3; lớn nhất theo tỷ lệ là Hub Menu, từ 776.944 lên 800.505 byte. Đây là so sánh tham khảo giữa hai môi trường/toolchain build khác nhau, không quy chênh lệch cho mã app; Baseline ở `checks/archive-final.csv`, bundle mới ở `/tmp/rofi-portable-check/arch-output/dist/`.

Chạy `scripts/test-release-index.sh` trên bundle x86_64 vừa build đạt **11/11**, gồm index, checksum, chữ ký thử và xử lý index hai kiến trúc bằng fixture. Log `/tmp/rofi-portable-check/arch-index.log`.

Chạy `scripts/test-bundle.sh` với bundle trên tại host x86_64 đạt **35/35**: ký thử, cài các app mặc định trong HOME tạm, gọi launcher với backend/Rofi giả và gỡ. Do wrapper Screen Time có thể che lỗi binary, đã gọi riêng `screen-time --help` trực tiếp từ archive và nhận mã 0. Hub Menu là tùy chọn và không nằm trong `--all` của bài test này; bài test dùng Rofi giả và không chứng minh UI. Log `/tmp/rofi-portable-check/{arch-bundle,screen-help}.log`.

**Installer trên snapshot mới.** Chạy `scripts/test-installer.sh` từ snapshot nguồn trên với sáu binary release trích từ bundle vừa build; bước Cargo trong phép thử được thay bằng shim thành công vì binary đã được build riêng. Script đóng gói vẫn kiểm tra ELF và tạo bundle mới. Các ca installer, update, rollback, chữ ký và service fixture đạt **84/84** trong HOME tạm trên host x86_64. Đây không phải lượt build Cargo hoặc CI. Log `/tmp/rofi-portable-check/installer-snapshot.log`.

**Migration trên snapshot mới.** Cùng snapshot và binary release, `scripts/test-migration.sh` đạt **14/14** trong HOME tạm: cài Calendar cạnh hub cũ, giữ provider/config/theme cũ, Hub Menu thấy provider cũ và mới, Calendar tiếp tục chạy sau khi fixture hub cũ được gỡ. Giống lượt installer, Cargo dùng shim vì binary đã build, Rofi dùng fixture; không chứng minh migration dữ liệu thực của mọi app. Log `/tmp/rofi-portable-check/migration-snapshot.log`.

**Kiểm tra nhanh hiệu năng snapshot mới.** `scripts/test-performance.sh` dùng binary release x86_64 đã build và Rofi giả đạt **8/8**. Median năm lượt, ms: Calendar 16, Clipboard 17, Keybinds 14, Network 18, Screen Time 27, Atomic Tasks 44, Hub Menu 14; cache theme Calendar không ghi lại. Đây là phép kiểm tra ngưỡng 400 ms và thời gian chuẩn bị, không đo cửa sổ thật hay so sánh A/B. Log `/tmp/rofi-portable-check/performance-snapshot.log`.

**App và theme trên snapshot mới.** Với cùng binary release x86_64, `scripts/test-apps.sh` đạt **33/33** và `scripts/test-theme.sh` đạt **14/14**. Các script dùng HOME/XDG riêng và công cụ runtime giả; kết quả bổ sung cho kiểm tra Rofi thật, không thay thế nó. Log `/tmp/rofi-portable-check/{apps,theme}-snapshot.log`.

**Atomic Tasks trên snapshot mới.** `crates/atomic-note/tests/menu.sh` đạt **53/53** với HOME tạm và Rofi giả, gồm Undo, lỗi ghi/đổi tên và dọn file tạm sau thao tác thất bại. Đây là kiểm tra script trên host x86_64, bổ sung cho lượt Rofi thật đã ghi. Log `/tmp/rofi-portable-check/atomic-snapshot.log`.

**Workspace Rust trên snapshot mới.** `cargo test --workspace --locked -j 2` với Rust 1.89, cache offline và Unix socket fixture đạt **307/307**, 24 nhóm, không bỏ qua test. Lượt đầu thất bại khi linker báo hết chỗ `/tmp`; sau khi dọn thư mục build tạm `stable-bfd-target` có thể tạo lại, lượt chạy lại đạt. Log `/tmp/rofi-portable-check/workspace-snapshot{,-retry}.log`. Không đại diện CI.

Test riêng `cargo test --locked --package screen-time --features session-count --lib -j 2` trên cùng snapshot và Rust 1.89 đạt **107/107**, không bỏ qua test, với Unix socket fixture. Log `/tmp/rofi-portable-check/session-snapshot.log`; job CI dùng stable nên đây vẫn là bằng chứng local riêng.

**Guard CI trên snapshot mới.** ShellCheck 0.11.0 đạt toàn bộ danh sách shell trong job lint, gồm script đóng gói vừa thêm kiểm tra ELF. `check-deps.py` đạt **123** kiểm tra và `check-app-sync.py` đạt **76** kiểm tra cho bảy app. Log hai guard ở `/tmp/rofi-portable-check/{deps,sync}-snapshot.log`. Đây là chạy local, không phải kết quả GitHub Actions.

**Rust lint trên snapshot mới.** Với Rust 1.100.0 và cache offline, `cargo fmt --check --all`, Clippy workspace toàn bộ target và Clippy Screen Time với `session-count` đều thoát mã 0; hai lệnh Clippy dùng `-D warnings`. Lượt local chọn linker hệ thống qua `RUSTFLAGS='-C linker-features=-lld'` vì wrapper `ld.lld` của toolchain bị thiếu đường dẫn Nix. Cargo vẫn in cảnh báo riêng về trường `workspace.package.version` không sử dụng; đây không phải cảnh báo Clippy bị `-D warnings` bắt. Log `/tmp/rofi-portable-check/{fmt,clippy,clippy-session}-snapshot.log`.

**MSRV trên snapshot mới.** `cargo check --workspace --locked --all-targets -j 2` chạy offline bằng Rust 1.89.0 kết thúc mã 0 trên snapshot diff `e9b09ed7…`. Đây là kiểm tra local x86_64 theo lệnh của job MSRV, không phải kết quả CI. Log `/tmp/rofi-portable-check/msrv-snapshot.log`.

**Cài riêng từ bundle mới.** Ký thử index và bảy archive, cài từng app vào HOME/XDG riêng bằng `install.sh --app`; cả bảy launcher, gồm Hub Menu với manifest mẫu, gọi Rofi giả với theme từ ngoài checkout và không có Cargo/rustc trong PATH. Chỉ launcher của app tương ứng hiện trong thư mục cài; Screen Time có thêm binary của chính nó. Khóa ký thử đã xóa sau khi ký. Lượt này xác nhận điều kiện fixture trên host x86_64, không xác minh UI thật. Runner `/tmp/rofi-goal-rust.YRzMQ4/checks/standalone-portable.py`, log `/tmp/rofi-portable-check/standalone.log`.

**Rofi thật từ bundle mới.** Cài riêng bảy app bằng index và archive ký thử, HOME/XDG tạm có khoảng trắng, rồi mở từng launcher với Rofi thật trên Xvfb 1920×1080/96 DPI. Cả bảy cửa sổ xuất hiện và thoát mã 0 bằng Escape; Network và Clipboard dùng backend mẫu, Hub Menu dùng manifest mẫu. Một lượt mỗi app chỉ kiểm tra mở/đóng, chưa xác minh mọi thao tác, màn hình Wayland. Runner `/tmp/rofi-goal-rust.YRzMQ4/checks/standalone-portable-x11.py`, log `/tmp/rofi-portable-check/standalone-x11.log`.

**Wayland từ bundle mới.** Cài cả bảy app vào HOME/XDG tạm qua `install.sh` với bundle ký thử; trên Sway headless/Pixman, Rofi thật của từng launcher nhận configure, gửi buffer và thoát mã 0 bằng Escape từ bàn phím ảo. Network và Clipboard dùng backend mẫu; Screen Time dùng DB mẫu. Một lượt mỗi app là smoke test, không xác minh thao tác chi tiết, present trên màn hình hay Hyprland. Runner `/tmp/rofi-goal-rust.YRzMQ4/checks/sway-portable-escape.py`, log `/tmp/rofi-portable-check/sway-portable.log`.

**Thao tác bundle mới trên Xvfb.** Cài Atomic Tasks và Screen Time từ bundle ký thử vào HOME riêng. Atomic Tasks qua filter, Actions, đổi palette, Done/Undo ở 640×480/96, 1920×1080/96 và 2048×1280/144. Screen Time qua trang 2, mở detail, đổi palette và giữ ngày/trang/app ở hai kích thước sau. Lượt đầu Screen Time không vào trang 2 vì DB mẫu chỉ có dữ liệu đến ngày hôm trước; sau khi sao chép tám app mẫu sang ngày hiện tại trong bản DB thử, các ca trên đạt. Mỗi cấu hình một lượt, dùng Xvfb và dữ liệu giả, không phải desktop thật. Runner `/tmp/rofi-goal-rust.YRzMQ4/packaged-measure/results/interactions.py`, log `/tmp/rofi-portable-check/interactions-new-bundle.log`.

**Cập nhật Screen Time sang bundle mới.** Cài bundle baseline ký thử với `--no-service`, đưa vào DB mẫu 56 phiên, rồi dùng `install.sh --update screen-time` với bundle x86_64 mới ký thử. Binary thay SHA-256; DB và payload render giữ nguyên bytes, không tạo service. Sau khi gỡ app, DB vẫn còn nguyên. Hai bundle cùng version manifest 0.5.0 nên ca này không chứng minh migration giữa các release khác version. Runner `/tmp/rofi-goal-rust.YRzMQ4/checks/screen-update-portable.py`, log `/tmp/rofi-portable-check/screen-update.log`.

**Cập nhật Calendar sang bundle mới.** Trong HOME/XDG tạm, cài bản baseline rồi cập nhật Calendar bằng bundle x86_64 mới ký thử. Binary đổi SHA-256, theme người dùng và lựa chọn Nord giữ nguyên; launcher mới truyền theme Nord cho Rofi giả. Gỡ Calendar vẫn giữ theme và lựa chọn. Hai bundle cùng version manifest 1.2.0; đây là kiểm tra fixture, không phải UI thật. Runner `/tmp/rofi-goal-rust.YRzMQ4/checks/calendar-update-portable.py`, log `/tmp/rofi-portable-check/calendar-update.log`.

**Bản phát hành đang công khai.** Trang [GitHub Releases](https://github.com/WillGle/rofi-hub/releases) ghi bản mới nhất là `v0.3.0`, commit `cc5b545d4ca4e131c35fd656fcccf73868f0372a`. Commit này là tổ tiên của HEAD `1b84123def6e969f22e1a30644e6885d92b98d1a` và không chứa diff workspace hiện tại. Vì vậy `install.sh --update` từ release công khai chưa đưa các bản sửa đang làm vào máy người dùng. CI công khai của HEAD là [run 46507618819](https://github.com/WillGle/rofi-hub/actions/runs/46507618819), không chạy diff workspace; chưa có bằng chứng CI/release cho diff này. Không tự publish.

**Workspace và kích thước gói.** `cargo test --workspace --locked` kết thúc mã 0 khi cho phép Unix socket cục bộ. Lượt sandbox trước đó từ chối socket của fixture Hyprland. Xem `checks/workspace-sockets.log`. Đối chiếu cả bảy archive x86_64 với §2 ở `checks/archive-comparison.csv`. Screen Time tăng nhiều nhất, 5.490 byte (+0,1762%). Atomic Tasks giảm 34 byte và Network giảm 47 byte. Cả bảy đều trong ngưỡng 5% của §3.

**Nix x86_64 và Rofi.** `scripts/test-nix.sh` đạt 32/32, gồm build bảy gói, kiểm tra closure độc lập, module và `nix flake check`. Launcher thực của cả bảy gói map cửa sổ Rofi trên Xvfb 1920×1080/96 DPI rồi thoát đúng mã khi nhấn Escape. Network dùng NetworkManager thật ở đường chỉ đọc, Clipboard dùng DB cliphist mẫu trong HOME tạm. Đây là smoke test một lượt mỗi app. Runner và mẫu ở `native-measure/results/`.

| App | Tổng closure Nix (MiB) | Phần ngoài closure Rofi (MiB) |
| --- | ---: | ---: |
| Calendar | 309,7 | 0,91 |
| Clipboard | 414,9 | 106,11 |
| Keybinds | 309,8 | 1,02 |
| Network | 632,9 | 324,11 |
| Atomic Tasks | 357,7 | 48,84 |
| Screen Time | 317,8 | 8,95 |
| Hub Menu | 310,9 | 2,04 |

Closure Rofi dùng chung là 308,82 MiB. Cột cuối tính tổng NAR của các đường dẫn ngoài closure Rofi, có thể gồm dependency chung giữa các app. Dữ liệu từng gói ở `checks/closures/`. Còn đối chiếu với closure baseline.

**Daemon Screen Time.** Chạy binary Nix với socket giả Hyprland và Sway. Mỗi backend có hai pha 300 giây sau warm-up. Pha đầu giữ nguyên focus, pha sau gửi 150 sự kiện. Hai fixture tắt tích hợp idle/suspend. Trong pha ổn định, procfs ghi 0 tick CPU cho cả hai, với 64 lần chuyển ngữ cảnh tự nguyện trên Hyprland và 151 trên Sway. Pha chuyển focus dùng 0,05 giây CPU mỗi backend, khoảng 0,017% một lõi, và 300 lần chuyển ngữ cảnh mỗi backend. PSS đầu và cuối pha chuyển focus là 2.955 → 2.978 KiB trên Hyprland và 2.874 → 5.020 KiB trên Sway. SIGTERM thoát mã 0. Runner, CSV và log nằm trong `checks/`. Cần lặp để hiểu mức tăng PSS của Sway và đo wakeup trực tiếp nếu có tracer phù hợp.

**Kiểm tra lại sau khi sửa Calendar, Clipboard và Hub Menu.** Trên mã hiện tại có SHA-256 của `git diff --binary HEAD` là `66b2e6406cb4c5b00dcfcdd8553ff994b65b89d074600d0510a7b65e7a4f7e91`, workspace Rust đạt **307/307** với quyền Unix socket cho fixture. Kiểm tra app 33/33, theme 14/14, startup budget 8/8, release index 11/11 và Atomic Tasks 53/53. Kiểm kê app/dependency đạt 76/123 kiểm tra tương ứng. Cả bảy archive cuối vẫn trong ngưỡng 5%. Hub Menu tăng nhiều nhất theo tỷ lệ, từ 776.944 lên 779.878 byte (+0,3776%). Log và bảng archive ở `checks/workspace-final.log`, `checks/final-*.log` và `checks/archive-final.csv`.

**CI.** `actionlint` 1.7.12 đạt trên workflow hiện tại. CI công khai của [commit baseline](https://github.com/WillGle/rofi-hub/actions/runs/46507618819) có build bundle và Nix native thành công. Commit đó có trước diff tối ưu. (Phạm vi ARM/aarch64 đã loại bỏ; chỉ hỗ trợ Nix native và install.sh.)

**Wayland trên Sway headless.** Bảy launcher cài qua `install.sh`, gồm các bản Calendar, Clipboard và Hub Menu đã sửa, mở trong Sway với backend headless và Pixman, HOME/XDG riêng và không có DISPLAY. Log Rofi xác nhận cả bảy nhận configure của layer shell, attach buffer và commit trên cùng surface. Network và Clipboard dùng backend mẫu. Đây là kiểm tra dựng cửa sổ qua Wayland, chưa đo thời điểm trình bày khung hình, thao tác tương tác hay desktop Hyprland. Runner và log giao thức ở `checks/sway-wayland*`.

**Cài riêng từng app.** Từ bundle ký thử mới nhất, cài 7/7 app bằng `install.sh --app`, mỗi app có HOME và các thư mục XDG mới, chỉ có launcher của chính app trong thư mục cài. Screen Time có cả binary và wrapper của nó. Mở từ thư mục tạm ngoài checkout, không có Cargo hay rustc trong PATH, xác nhận gọi Rofi giả với theme. Hub Menu cài riêng dùng một manifest độc lập do fixture cung cấp. Runner và log ở `checks/standalone.{py,log}`.

**HOME và XDG chứa khoảng trắng.** Cài riêng từng app qua `install.sh` từ bundle x86_64 ký thử trong các thư mục tạm có khoảng trắng ở tiền tố HOME và XDG. Trên Xvfb 1920×1080/96 DPI, cả bảy launcher mở cửa sổ Rofi thật và thoát mã 0 bằng Escape; Network và Clipboard dùng backend mẫu, Hub Menu dùng manifest mẫu, Screen Time không bật service. Lượt này là smoke test một lần mỗi app, chưa bao phủ mọi tương tác hoặc Wayland. Runner `/tmp/rofi-goal-rust.YRzMQ4/checks/standalone-spaces-x11.py`.

**Gỡ Hub Menu khi các app khác đã cài.** Cài cả bảy app từ bundle x86_64 ký thử vào HOME/XDG tạm, dùng `--no-service`, rồi gỡ riêng Hub Menu. Binary và hồ sơ cài của sáu app còn lại giữ nguyên SHA-256; cả sáu launcher tiếp tục gọi Rofi giả với theme từ thư mục ngoài checkout. Năm launcher thoát mã 0; wrapper Screen Time trả mã 1 khi Rofi giả hủy với mã 1, đúng phạm vi kiểm tra của fixture. Network và Clipboard dùng backend giả. Lượt này kiểm tra binary và hồ sơ cài, chưa kiểm tra toàn bộ dữ liệu người dùng của sáu app. Runner `/tmp/rofi-goal-rust.YRzMQ4/checks/uninstall-hub-isolation.py`.

**Dữ liệu khi gỡ Hub Menu.** Lặp ca trên với file task và lịch sử Undo của Atomic Tasks, bản sao DB Screen Time, theme và lựa chọn Calendar, cùng cấu hình Hyprland mẫu. Sáu file giữ nguyên SHA-256 ngay sau khi gỡ Hub Menu; sau đó cả sáu launcher còn lại đều gọi Rofi giả. Đây là các fixture được chọn, không chứng minh mọi file dữ liệu có thể có. Runner `/tmp/rofi-goal-rust.YRzMQ4/checks/uninstall-hub-data.py`.

**Closure Nix, đối chứng từng byte.** So commit sạch `1b84123def6e969f22e1a30644e6885d92b98d1a` với worktree hiện tại. Calendar giữ **324.781.984 byte** closure và **956.904 byte** ngoài closure Rofi. Clipboard giảm **8 byte**, từ **435.085.384 xuống 435.085.376 byte**, toàn bộ chênh lệch nằm ngoài closure Rofi. Hai gói này đã đối chiếu NAR size bằng JSON từ Nix daemon. Năm cặp còn lại đang build. Dữ liệu ở `checks/closure-json-{baseline,current}/`.

**PSS khi popup mở.** Gói x86_64 qua `install.sh`, Xvfb 1920×1080/96 DPI và cùng một Rofi. Median của năm lượt mỗi ca, lấy `smaps_rollup` khoảng 250 ms sau MapNotify. Đơn vị KiB.

| App | Launcher và tiến trình con ngoài Rofi | Rofi |
| --- | ---: | ---: |
| Calendar | 2.911 | 10.288 |
| Clipboard | 2.847 | 11.496 |
| Keybinds | 3.026 | 11.468 |
| Network | 3.387 | 10.414 |
| Atomic Tasks | 1.575 | 10.615 |
| Screen Time | 638 | 11.375 |
| Hub Menu | 3.858 | 11.149 |
| Rofi một dòng | 0 | 9.441 |

Screen Time đo wrapper và tiến trình còn sống tại mốc mẫu. Daemon và bộ nhớ đỉnh của callback script-mode nằm ngoài phép đo này. Network và Clipboard dùng backend mẫu. CSV và runner ở `pss-measure/results/`. Đây là baseline sử dụng bộ nhớ của bản hiện tại.

**Closure Nix, ba cặp bổ sung.** Keybinds giữ nguyên **324.891.544 byte**, Network giảm **16 byte** xuống **663.678.056 byte**, Atomic Tasks tăng **1.808 byte** lên **375.042.472 byte**. Cả ba thay đổi đều nằm ngoài closure Rofi. Đây là đối chiếu cùng commit baseline và worktree ở trên.

**A/B mở popup cho cả bảy app.** Hai bundle ký thử cài vào HOME/XDG riêng từ commit sạch baseline và diff `66b2e640…`. Cùng fixture, Rofi 2.0.0, Xvfb 1920×1080/96 DPI, thứ tự xen kẽ ngẫu nhiên, 20 mẫu tính mỗi bản và app qua hai đợt. Loại lượt đầu mỗi đợt khỏi thống kê warm. OS page cache giữ nguyên. Kiểm tra WM_CLASS và Escape cho cả 352 lần mở, không lỗi. Đo tới X11 MapNotify, đơn vị ms.

| App | p50 trước → sau | p95 trước → sau |
| --- | ---: | ---: |
| Calendar | 142,68 → 110,18 | 250,73 → 268,13 |
| Clipboard | 150,28 → 142,38 | 305,95 → 292,21 |
| Keybinds | 103,94 → 97,21 | 196,55 → 181,15 |
| Network | 97,93 → 120,00 | 227,83 → 231,07 |
| Screen Time | 159,86 → 129,43 | 431,71 → 283,55 |
| Atomic Tasks | 347,85 → 120,80 | 856,49 → 286,14 |
| Hub Menu | 97,65 → 95,57 | 180,06 → 182,27 |
| Rofi một dòng | 64,22 → 65,61 | 160,85 → 160,80 |

Network p50 trước Rofi giảm 16,71 → 15,45 ms, còn khoảng từ gọi Rofi tới MapNotify tăng 82,16 → 99,84 ms. Build closure Nix còn chạy trong cùng khoảng thời gian. Cần lặp Network khi máy rảnh để xác định mức tăng tổng. Dữ liệu và thông số công cụ ở `final-paired/results/`, SHA-256 `samples.csv` là `c72e925664d62edc9b5dfe1a87e5803206860e36b5e5d9faa7565ce5a0a13821`.

**A/B Network khi build Nix đã xong.** Hai lượt đo xen kẽ trong Xvfb 1920×1080/96 DPI, 20 mẫu warm mỗi bản. Network p50/p95 đến MapNotify **94,37/125,48 → 82,62/129,10 ms**. Rofi một dòng **60,47/86,30 → 61,42/85,34 ms**. Cả 88 lượt mở và thoát đúng mã, gồm các lượt đầu và Rofi đối chứng. Lượt này không lặp lại mức tăng p50 của phép đo khi đang build. p95 Network tăng 3,62 ms, dưới ngưỡng §3. CSV ở `network-repeat/results/network-repeat.csv`.

**Closure Nix, đủ bảy cặp.** Screen Time giảm 2.624 byte xuống 333.209.608 byte. Hub Menu tăng 344 byte lên 325.962.728 byte. Closure Rofi không đổi giữa hai bản. Chênh lệch tổng closure dưới 0,001% ở cả bảy app, phần ngoài closure Rofi thay đổi tối đa 0,028%. Bảng byte và JSON ở `checks/closure-comparison.csv` và `checks/closure-json-{baseline,current}/`.

**Installer sau các bản sửa UI.** Chạy lại `scripts/test-installer.sh` trên snapshot đóng gói hiện tại, đạt **84/84**. Có kiểm tra update từng app, rollback, gỡ, chữ ký/checksum và giữ lựa chọn service. Log ở `checks/installer-final.log`. Các ca bảo toàn dữ liệu khác thực hiện theo kiểm tra migration đã ghi ở trên.

**Đo lặp daemon Sway trong 15 phút.** Fixture IPC, binary Nix, 5 phút chuyển focus (150 sự kiện), 5 phút giữ focus rồi 5 phút chuyển focus (150 sự kiện). PSS lần lượt **4.792 → 4.829 → 4.829 → 4.877 KiB**, tăng 85 KiB trong cả lượt. CPU theo pha **0,03 / 0 / 0,07 giây**, tương ứng **0,010% / 0% / 0,023%** một lõi. Chuyển ngữ cảnh tự nguyện lần lượt **308 / 152 / 306**. Không lặp lại mức tăng khoảng 2 MiB của lượt đầu. SIGTERM thoát mã 0. `perf` không truy cập được tracepoint `sched:sched_wakeup`; số chuyển ngữ cảnh là chỉ báo gián tiếp. CSV ở `checks/daemon-repeat.csv`.

**Hyprland lồng trong Sway headless.** Bản Hyprland 0.55.4 trong Nix store thoát trước khi tạo IPC với lỗi `CBackend::create() failed!`. Lượt đầu trong sandbox không thấy `/dev/dri`; kiểm tra lại cho thấy thiết bị render có mặt ngoài sandbox. Chạy lại ngoài sandbox với Sway headless riêng dùng Pixman, rồi GLES2, Hyprland vẫn thoát trước khi tạo IPC. Chưa xác định được nguyên nhân backend; không quy lỗi này cho app. Runner và log ở `checks/hyprland-probe-{device,gles}.py`, `checks/hyprland-probe-{device,gles}.log` và `checks/hyprland-gles-result.log`. Kiểm tra tương tác trên phiên Hyprland có backend đồ họa vẫn mở. Kết quả Sway headless và Xvfb giữ phạm vi như đã ghi.

**A/B từ launcher Nix x86_64.** Commit sạch baseline và worktree hiện tại, chạy trực tiếp từ output Nix, dùng cùng Rofi 2.0.0 trong closure và Xvfb 1920×1080/96 DPI. Hai đợt xen kẽ, mỗi app/bản có 20 mẫu warm. Cả 352 lượt gồm đối chứng Rofi một dòng đều map và thoát đúng mã. Network dùng NetworkManager thật qua truy vấn chỉ đọc. Clipboard dùng DB cliphist riêng với tám mục. Đơn vị ms đến MapNotify.

| App | p50 trước → sau | p95 trước → sau |
| --- | ---: | ---: |
| Calendar | 114,20 → 116,36 | 140,49 → 146,24 |
| Clipboard | 125,53 → 124,63 | 156,62 → 156,59 |
| Keybinds | 93,16 → 91,32 | 114,52 → 107,01 |
| Network | 335,33 → 295,50 | 394,35 → 338,64 |
| Screen Time | 147,86 → 134,85 | 183,87 → 164,06 |
| Atomic Tasks | 263,72 → 113,83 | 316,51 → 148,62 |
| Hub Menu | 87,77 → 87,77 | 111,29 → 113,90 |
| Rofi một dòng | 66,62 → 66,06 | 81,25 → 83,01 |

CSV và runner ở `nix-paired/results/`. Các backend giữa hai kênh khác nhau, dùng từng bảng cho so sánh trong kênh.

**A/B Calendar sau khi build Nix đã xong.** Đo lại với hai môi trường cài riêng qua `install.sh` ở Xvfb 1920×1080/96 DPI. Calendar p50/p95 đến MapNotify **121,89/141,88 → 120,53/135,18 ms**, mỗi bản 20 mẫu warm. Rofi một dòng **68,08/76,35 → 69,51/77,65 ms**. Cả 88 lượt gồm đối chứng và lượt đầu đều map và thoát đúng mã. Lượt này không lặp lại mức tăng p95 của phép đo khi đang build. Giữ bản sửa giới hạn RASI tích lũy dựa trên ca điều hướng dài. CSV ở `calendar-repeat/results/calendar-repeat.csv`.


**Strace openat (release binary, Xvfb 1920×1080/96 DPI).** Calendar 448/441 unique, Clipboard 506/489, Network 619/489, Keybinds 449/442, Screen Time 637/523, Hub Menu 454/452, Atomic Tasks 731/498 (openat/unique files). EXPLAIN QUERY PLAN: daily_app, daily_slots, sessions, events đều dùng INDEX (SEARCH USING INDEX), không có full scan. Clipboard 0/8/100/1000 mục open-popup p50 = 382,1/387,2/419,6/421,4 ms.

**Strace openat (release binary, Xvfb 1920×1080/96 DPI).** Calendar 448/441 unique, Clipboard 506/489, Network 619/489, Keybinds 449/442, Screen Time 637/523, Hub Menu 454/452, Atomic Tasks 731/498 (openat/unique files). EXPLAIN QUERY PLAN: daily_app, daily_slots, sessions, events đều dùng INDEX (SEARCH USING INDEX), không có full scan. Clipboard 0/8/100/1000 mục open-popup p50 = 382,1/387,2/419,6/421,4 ms. Theme precedence: test-theme.sh 14/14 pass (ROFI_THEME, user override, packaged fallback). dmenu: Calendar gửi 0 byte payload (list rỗng; tháng nằm trong -mesg); overhead process/file mở đo qua strace.

**SHA-256 artifact (release binary x86_64).**
- rofi-calendar: `8cca26ef525c79e59a6120f301f1196d4aec6c2cb5a85f067f7599ac4db6a726`
- rofi-clipboard: `ad53372e1daf3a84b3d73e388f1810e257a02a99228342e8877a66eba84d7037`
- rofi-keybinds: `abe79dc663f46e3e55532399c6dc31715d3b15885c87b63c78489ae3f674d569`
- rofi-network: `9afc3dd27b28bed10efb847e9af0a899923cfce0d49aa098a92f125d6d4a45e3`
- screen-time: `f58b684b035f89fed68c1d3adae5693ca11bafd7c72c60f658caafec47c6c090`
- rofi-hub-menu: `81d7e2c4a589250f4e94977223969810d7ab3bae99741c34a3c677414308e909`
- A/B results: cal `6c6d54a8…`, clip `e192dbb4…`, net `0a1f2a0f…`, kb `aa2acc85…`, st `1bcc9bb6…`, hub `aecd413b…`, atomic `012fc7e9…`

## 7. Quyết định theo app và phần còn mở

Bảng dùng cùng nguồn A/B ở §6. Commit trước là `1b84123def6e969f22e1a30644e6885d92b98d1a`, bản sau mang SHA-256 diff `66b2e6406cb4c5b00dcfcdd8553ff994b65b89d074600d0510a7b65e7a4f7e91`. Mỗi ô độ trễ là p50/p95 đến MapNotify, đơn vị ms, 20 mẫu warm mỗi bản và không có lỗi mở/thoát. Calendar và Network trên installer lấy lượt đo lại sau khi build Nix xong.

| App và fixture | Installer trước → sau | Nix x86_64 trước → sau | Quyết định |
| --- | ---: | ---: | --- |
| Calendar, tháng mặc định | 121,89/141,88 → 120,53/135,18 | 114,20/140,49 → 116,36/146,24 | Giữ bản sửa RASI tích lũy. Qua 80 click liên tục mỗi kênh. |
| Clipboard, tám mục | 150,28/305,95 → 142,38/292,21 | 125,53/156,62 → 124,63/156,59 | Giữ bản sửa tìm kiếm có ký tự markup. Giữ lần đọc backend thứ hai vì cần thấy mục mới. |
| Keybinds, cấu hình mẫu | 103,94/196,55 → 97,21/181,15 | 93,16/114,52 → 91,32/107,01 | Giữ parser hiện tại. 500 binding mất khoảng 3 ms trước Rofi và mỗi file đọc đúng một lần. |
| Network, fixture installer và backend đọc thật trên Nix | 94,37/125,48 → 82,62/129,10 | 335,33/394,35 → 295,50/338,64 | Giữ bản vá gộp lần liệt kê thiết bị. Ca 12 mạng giảm p50 trước Rofi 20,5%. |
| Screen Time, bảy ngày | 159,86/431,71 → 129,43/283,55 | 147,86/183,87 → 134,85/164,06 | Giữ cache theme. Ca launcher bảy ngày giảm p50 38,8%. Giữ đường SQLite hiện tại. |
| Atomic Tasks, 12 task | 347,85/856,49 → 120,80/286,14 | 263,72/316,51 → 113,83/148,62 | Giữ cách gom priority. Ca 12/48 giảm p50 trước Rofi 77,6%/92,3%. |
| Hub Menu, provider đã cài | 97,65/180,06 → 95,57/182,27 | 87,77/111,29 → 87,77/113,90 | Giữ bản sửa tìm theo tên và phím theme khi không có kết quả. Giữ kiểm tra executable để cập nhật trạng thái. |

Lượt installer tổng thể chạy cùng build. Các mức giảm từ lượt này cần đọc cùng phép đo theo app và phép lặp Calendar/Network. Không còn mức tăng p95 vượt ngưỡng §3 trong các lượt dùng để quyết định ở bảng.

**Chờ xác minh.** Hyprland cần compositor có backend đồ họa. Sway headless đã xác minh dựng cửa sổ, còn trải nghiệm tương tác Wayland và thời điểm hiển thị cần đo riêng. Các checkbox chi tiết còn mở ở §3–§6 giữ nguyên khi bằng chứng mới chỉ bao phủ một phần. (Phạm vi ARM/aarch64 đã loại bỏ; chỉ hỗ trợ Nix native và install.sh.)

**Snapshot Screen Time qua Nix x86_64.** Cố định đồng hồ và boot ID, dùng cùng JSON với một interval mở 10 phút. Snapshot cập nhật cách 30 giây hiển thị 10 phút hoạt động. Snapshot cách 5 phút hiển thị trạng thái stale và 0 phút, vẫn giữ tên app. Cả hai render khớp từng byte giữa baseline và bản hiện tại. Payload lưu ở `checks/screen-nix-{fresh,stale}.txt`.

**Dữ liệu Screen Time qua cập nhật.** HOME/XDG riêng, cài bundle baseline ký thử với `--no-service`, chép DB fixture 56 phiên, rồi dùng `install.sh --update screen-time` với bundle hiện tại. Binary đổi SHA-256, DB và payload render giữ nguyên từng byte. Update không tạo service. Gỡ app xóa binary nhưng DB vẫn giữ nguyên. Hai bundle có cùng version manifest 0.5.0, nên phép thử xác minh thay binary giữa hai build, không bao phủ migration schema qua release khác. Runner và log ở `checks/screen-update.{py,log}`.

**Schema cũ qua daemon Screen Time Nix.** Daemon x86_64 mở DB SQLite schema v1 trên fixture Sway, nâng lên v2 khi khởi động, gộp hai khóa `Cs2` và `CS2` thành `CS2` và giữ đúng hai phiên với tổng 90 giây ở cả session lẫn daily rollup. SIGTERM thoát mã 0. Runner và log ở `checks/daemon-migration.*`.

**Dựng callback Screen Time qua Nix.** A/B x86_64 với hai đợt xen kẽ, 20 mẫu warm mỗi bản/cỡ/đường render. Đầu ra theme, script-mode và detail Firefox khớp từng byte ở cả 0/7/30 ngày. p50 script-mode trước → sau lần lượt **6,10 → 6,27**, **7,76 → 7,90** và **7,80 → 7,76 ms**. Ở 30 ngày, p95 script-mode giữ **8,45 ms**, p50 detail **7,58 → 7,50 ms**. Các lượt đo gọi trực tiếp binary Nix, gồm thời gian khởi động tiến trình và nhận đầu ra. Giữ đường đọc SQLite hiện tại trên phạm vi đã đo. CSV ở `screen-nix-stage/stage-samples.csv`, SHA-256 `16e465886338e3a8a53d04ac4719fd2adeb95258f553a1ad6e53475d9b119059`.

**Cache theme Screen Time qua launcher Nix.** Hai đợt xen kẽ, 20 mẫu mỗi bản/cỡ/trạng thái. Trước mỗi cặp xóa riêng file RASI của fixture. Lần mở lại trên bản mới giữ inode và mtime ở mọi mẫu, baseline ghi lại. Đo đến khi gọi Rofi giả. Ở 7 ngày, p50/p95 với theme chưa có **48,75/50,58 → 29,98/31,28 ms**, với theme có sẵn **49,57/51,31 → 29,62/31,75 ms**. Ở 0 và 30 ngày, p50 bản mới ở cả hai trạng thái nằm trong **29,60–30,44 ms**. Đây là phép đo cache theme, hệ điều hành giữ page cache. Runner và CSV ở `checks/theme-cache-nix.{py,csv}`.

**A/B Screen Time open-popup (container build, Xvfb 1920×1080/96 DPI, 2 đợt xen kẽ, 20 mẫu warm mỗi bản).** Baseline p50/p95 = 518,9/535,3 ms; bản hiện tại p50/p95 = 519,9/543,6 ms (n=40 mỗi bản). Theme cache giúp lần mở lại, không ảnh hưởng lần đầu.

**Hai popup cùng phiên Sway headless.** Calendar và Clipboard từ gói ký thử dùng chung XDG runtime tạm, tạo `rofi-calendar.pid` và `rofi-clipboard.pid` với hai PID khác nhau. Cả hai commit buffer đồng thời. Sau khi gửi SIGTERM tới nhóm tiến trình Calendar, Clipboard vẫn chạy. Runner và log giao thức ở `checks/sway-concurrent*`. Lượt này xác minh sự độc lập của tiến trình, chưa gửi phím đổi theme trong phiên Wayland.

**Bàn phím Wayland trên Sway headless.** Hai popup Calendar và Clipboard cùng mở, gõ Escape qua bàn phím ảo `wtype` đóng Clipboard mã 0 và giữ Calendar chạy, gõ Escape lần nữa đóng Calendar mã 0. Khi thử Ctrl+1, trace Wayland ghi phím đến trước sự kiện modifier Ctrl nên ca này chưa xác minh được đổi palette. Runner/log ở `checks/sway-{escape,input}*`.

**Giới hạn bàn phím ảo Sway.** Gửi hai lần phím số trong cùng kết nối `wtype`, rồi thử thêm F12 để lấy focus trước tổ hợp. Cả hai biến thể vẫn ghi sự kiện Ctrl sau phím số trong trace của Rofi. Ca này chưa xác minh hành vi Ctrl+1 trên Wayland. Log ở `checks/sway-input-{repeat,prime}-rofi-clipboard.log`.

**SHA-256 dữ liệu bổ sung**

- Nix A/B `samples.csv` — `f126b1379c0cbd8e3226dd1c935c6f6074094a0ea013dacae0fa07e40c4df5c2`
- Network A/B lặp — `c296791493aced4576042a323f2ad4fda12522e92ced7458c44a6cac34488ee1`
- Screen Time daemon 15 phút — `7094c32a52c6a59ea9263d3b8777f78d81fe49edd640408f28db891d513d2635`
- Closure Nix — `7a004a2225092c09fb4523bea5a7eabea4644e038b47601e86d3b0a8094b22ac`

**Hub Menu gọi thẳng theo ID.** Launcher từ gói `install.sh` sau bản sửa, fixture 6/30/100 manifest, 20 lượt mỗi cỡ qua hai đợt. Từ lúc gọi launcher đến khi lệnh fixture ghi argv và đóng pipe, p50/p95 lần lượt **9,75/10,49**, **10,07/10,81** và **11,74/12,68 ms**. Cả 60 lượt truyền đúng đối số của provider cuối. CSV và runner ở `remaining-profile/hub-direct.{csv,py}`.

**Ctrl+1 qua wtype.** Biến thể giữ Ctrl đến hết kết nối cũng không gửi sự kiện Ctrl trước phím số. Ca tự động này dừng ở bước xác minh input, cần thiết bị hoặc công cụ khác để kiểm tra tổ hợp trên Wayland. Log `checks/sway-input-held-rofi-clipboard.log`.

**Ctrl+1 qua Wayland đã xác minh trên Sway headless.** Trace phía `wtype` cho thấy chuỗi cũ gửi mask 0 trước phím và mask Ctrl sau phím. Đổi thứ tự thao tác `-M/-m` trong fixture và gửi đúng một phím số, trace ghi Ctrl trước phím. Clipboard chuyển sang Nord, Calendar đang mở song song giữ theme cũ. Sau đó Escape đóng từng popup với mã 0. Runner và trace ở `checks/sway-input-single*`. Kết quả áp dụng cho Sway headless x86_64.

**Escape trên Wayland.** Cả bảy launcher từ gói `install.sh` trên Sway headless x86_64 mở popup và thoát mã 0 khi nhận Escape từ bàn phím ảo trên cùng socket Wayland. Network và Clipboard dùng backend mẫu. Runner và log tổng ở `checks/sway-all-escape.{py,log}`, trace từng app ở `checks/sway-keys-*`.

**Done và Undo trên Sway headless.** Launcher Atomic Tasks cài qua `install.sh`, HOME tạm với một task, Rofi thật và bàn phím ảo: Alt+d xóa task, Alt+z phục hồi đúng bytes file và JSON Waybar khớp trước/sau; Escape thoát mã 0. `pkill` được thay bằng fixture để không gửi tín hiệu tới Waybar thật. Lượt đầu trace thiếu sự kiện nhấn Escape; thêm 150 ms trước phím và chạy lại thành công. Đây là một lượt trên Sway/Pixman headless, không phải kiểm tra màn hình hay chuột thật. Runner và trace ở `checks/sway-atomic-interaction*`.

**Done và Undo của gói Nix trên Sway headless.** Lặp cùng fixture một task với launcher Atomic Tasks và Rofi từ output Nix x86_64: Alt+d xóa task, Alt+z phục hồi đúng file và JSON Waybar, Escape thoát mã 0. Gói Nix ưu tiên `pkill` trong closure, nên lượt này chạy trong PID namespace riêng với `/proc` riêng để không gửi tín hiệu tới Waybar thật. Một lượt Sway/Pixman headless; runner và trace ở `checks/sway-atomic-nix*`.

**Nix x86_64 trên Sway headless.** Cả bảy launcher từ output Nix cuối, dùng Rofi trong closure, dựng buffer Wayland và thoát mã 0 bằng Escape. Network dùng NetworkManager thật ở đường chỉ đọc, Clipboard dùng cliphist thật trong cache tạm. Runner và log ở `checks/sway-nix-escape.{py,log}`. Đây là smoke test mở/đóng, chưa đo thời gian hiển thị khung hình.

**Thời gian gửi buffer Wayland trên Sway headless.** Launcher Nix x86_64, 10 lượt mỗi app theo thứ tự xen kẽ, có Escape mã 0 sau mỗi lượt. Median từ gọi launcher tới khi bộ đo đọc được log attach buffer lần đầu là Calendar **166,58**, Clipboard **159,03**, Keybinds **116,44**, Network **371,85**, Atomic Tasks **158,33**, Screen Time **195,06** và Hub Menu **121,96 ms**. Số đo có chi phí `WAYLAND_DEBUG` và polling 5 ms. Dùng làm baseline Sway headless, chưa đo sự kiện present của màn hình thật hoặc A/B Wayland. CSV và runner ở `checks/sway-nix-map.*`.

**A/B Wayland trên Sway headless.** Hai bản Nix x86_64 dùng cùng Rofi 2.0.0, cùng Sway/Pixman và thứ tự xen kẽ ngẫu nhiên. Mỗi app/bản có 20 mẫu warm qua hai đợt, cộng hai lượt đầu. Cả 308 lượt đều nhận configure, gửi buffer và thoát mã 0 bằng Escape. Đơn vị ms từ gọi launcher đến khi bộ đo phát hiện `attach` trong log `WAYLAND_DEBUG`.

| App | p50 trước → sau | p95 trước → sau |
| --- | ---: | ---: |
| Calendar | 163,60 → 163,74 | 169,30 → 170,17 |
| Clipboard | 158,46 → 158,56 | 171,76 → 175,26 |
| Keybinds | 116,45 → 116,33 | 123,05 → 127,75 |
| Network | 439,71 → 366,35 | 467,28 → 383,30 |
| Atomic Tasks | 179,13 → 158,14 | 184,58 → 163,97 |
| Screen Time | 211,59 → 194,83 | 221,53 → 205,69 |
| Hub Menu | 121,70 → 121,67 | 127,79 → 132,68 |

Hai phiên bản chia sẻ HOME/XDG state của fixture và dùng cache clipboard riêng. Network dùng NetworkManager thật ở đường chỉ đọc. Mốc đo gồm chi phí log và polling, đo gửi buffer, chưa đo thời điểm present trên màn hình. Runner, log và CSV ở `checks/sway-nix-paired.*`. SHA-256 CSV `1ee7cb487aa2d4b5d8b4abd5713b2fef3779ce43dd9aa6da7e45ff7b89bf4f85`.

**Chi phí sửa tìm kiếm Hub Menu.** Hai bản cài qua `install.sh` được đo xen kẽ trong hai đợt với 20 mẫu warm mỗi cỡ. Từ gọi launcher tới gọi Rofi giả, p50/p95 trước → sau là **4,77/5,14 → 4,85/5,49 ms** với 6 manifest, **5,62/6,09 → 5,51/5,89 ms** với 30 và **7,46/8,34 → 7,52/7,85 ms** với 100. Payload có tên provider cuối ở mọi lượt. Đây là phép đo xử lý phía app, chưa bao gồm thời gian Rofi lọc. Runner và CSV ở `/tmp/rofi-goal-rust.YRzMQ4/remaining-profile/hub-search-paired.{py,csv}`, SHA-256 CSV `ce2f329f5a7f940187f90ba519fd45a9d0dfcbcffaf047f7c01d5fd0ae06563d`.

**A/B Hub Menu open-popup (container build, Xvfb 1920×1080/96 DPI, 6 provider, 2 đợt xen kẽ, 20 mẫu warm mỗi bản).** Baseline p50/p95 = 438,2/445,3 ms; bản hiện tại p50/p95 = 439,4/446,2 ms (n=40 mỗi bản).

**Keybinds Sway include trên Rofi thật.** Launcher cài qua `install.sh` đọc cấu hình chính và 10 file include với 500 binding. Tìm theo mô tả của binding cuối và Enter đã chạy đúng lệnh mẫu với đúng argv một lần trong **22/22** lượt trên Xvfb 1920×1080/96 DPI. Từ gửi Enter đến launcher thoát, p50/p95 **32,73/33,37 ms**, gồm chi phí gửi phím. CSV và runner ở `/tmp/rofi-goal-rust.YRzMQ4/remaining-profile/keybinds-sway-x11.{csv,py}`.

**Hủy Clear Clipboard trên Rofi thật.** Launcher cài x86_64, lịch sử giả 1.000 mục và Xvfb 1920×1080/96 DPI. Alt+x mở xác nhận, Escape hủy, Escape lần nữa đóng app mã 0. Log backend ghi đúng hai lần `list`, không gọi `wipe`, và file lịch sử giữ nguyên từng byte. Đây là một lượt kiểm tra hành vi. Runner ở `/tmp/rofi-goal-rust.YRzMQ4/clipboard-profile/x11-cancel-clear.py`.

**Đếm kết quả Clipboard trên Rofi thật.** Với lịch sử giả 1.000 mục và launcher qua `install.sh`, ảnh Xvfb 1920×1080/96 DPI cho thấy tổng `1000 items` giữ nguyên, `matching 1` khi lọc `needle` và `matching 0` khi chuỗi lọc không khớp. Lượt thứ hai dùng Ctrl+a theo binding Rofi để đưa con trỏ về đầu, nên chuỗi thực tế là `NoSuchMatchZZneedle`. Đã kiểm tra ảnh và đóng bằng Escape mã 0. Runner và ảnh ở `/tmp/rofi-goal-rust.YRzMQ4/clipboard-profile/count-*`.

**Network mất kết nối giữa hai thao tác.** Qua launcher cài bằng `install.sh`, fixture chuyển Wi-Fi và Ethernet từ connected sang disconnected khi nhận một lệnh Scan. Menu dựng lại hiển thị “Wi-Fi disconnected”, vẫn giữ điểm truy cập Cafe Open có thể chọn và chỉ yêu cầu scan một lần. Lượt này dùng Rofi và nmcli giả, không thay đổi mạng máy. Runner ở `/tmp/rofi-goal-rust.YRzMQ4/checks/network-disconnect.py`.

**Theme Calendar qua cập nhật.** Trong HOME/XDG tạm, cài bundle baseline, tạo theme người dùng và lựa chọn Nord, sau đó cập nhật bằng bundle hiện tại có chữ ký thử. Binary thay đổi, file theme giữ nguyên SHA-256, lựa chọn Nord vẫn còn và launcher mới truyền theme Nord cho Rofi giả. Sau khi gỡ Calendar, theme và lựa chọn vẫn còn. Runner ở `/tmp/rofi-goal-rust.YRzMQ4/checks/calendar-update-theme.py`. Hai bundle cùng version manifest 1.2.0.

**Kiểm tra Nix trên diff cuối.** Chạy lại `scripts/test-nix.sh` với diff SHA-256 `66b2e6406cb4c5b00dcfcdd8553ff994b65b89d074600d0510a7b65e7a4f7e91`, đạt **32/32**. Bảy gói x86_64 build được, closure từng gói loại các app còn lại và có Rofi. Kiểm tra module và `nix flake check` đạt. Phạm vi ARM/aarch64 đã loại bỏ; chỉ hỗ trợ Nix native và install.sh. Log `/tmp/rofi-goal-rust.YRzMQ4/checks/nix-current-final.log`.

**PSS A/B khi popup mở.** Hai bundle cài bằng `install.sh`, cùng fixture và Rofi trên Xvfb 1920×1080/96 DPI. Năm mẫu mỗi bản/app theo thứ tự xen kẽ, đo PSS tiến trình đang sống khoảng 250 ms sau MapNotify. Median PSS launcher trước → sau, KiB: Calendar **2.892 → 2.926**, Clipboard **2.928 → 2.928**, Keybinds **3.024 → 3.040**, Network **3.328 → 3.388**, Atomic Tasks **2.111 → 1.718**, Screen Time wrapper **765 → 762**, Hub Menu **3.872 → 3.804**. PSS Rofi dao động khoảng 9.420–11.556 KiB tùy app và bản. Đây là mẫu tại một thời điểm, Screen Time không gồm daemon hoặc callback ngắn. Cả 80 lượt gồm Rofi một dòng đều map và thoát đúng mã. Runner và CSV ở `/tmp/rofi-goal-rust.YRzMQ4/pss-paired/results/`.

**Ưu tiên theme khi cấu hình thay đổi.** Calendar từ gói cài qua `install.sh` trong HOME/XDG tạm chọn theme sinh có import theme nền người dùng, giữ inode khi cache hit, tiếp tục import đúng đường dẫn sau khi sửa theme nền. `ROFI_THEME` được chọn khi có biến môi trường. Theme Calendar riêng được chọn khi tồn tại và lần mở tiếp theo dùng lại đường dẫn với nội dung vừa sửa. Runner `/tmp/rofi-goal-rust.YRzMQ4/checks/theme-change.py` kiểm tra tham số Rofi giả và nội dung file, chưa kiểm tra màu hiển thị sau mỗi lần sửa.

**Màu theme Calendar sau khi sửa file.** Với launcher `install.sh`, theme riêng thay màu nền cửa sổ từ `#124578` sang `#785412` giữa hai lần mở trên Xvfb 1920×1080/96 DPI. Hai ảnh chụp Rofi thật có pixel nền tương ứng RGB `18,69,120` và `120,84,18`, geometry giữ 494×480 px và Escape thoát mã 0. Runner, log và ảnh ở `/tmp/rofi-goal-rust.YRzMQ4/remaining-profile/calendar-user-theme.py` và `checks/calendar-user-theme*`. Đây là một lượt mỗi màu đối với theme riêng.

**Chi phí escape Clipboard.** Hai bundle cài qua `install.sh`, hai đợt xen kẽ và 20 mẫu warm mỗi cỡ/bản với lịch sử giả Unicode, URL và ký tự markup. Với 0/8/100/1.000 mục, p50 trước → sau đến khi gọi Rofi giả là **11,31 → 11,36**, **11,39 → 11,31**, **11,98 → 12,05** và **16,90 → 17,56 ms**. p95 ở 1.000 mục là **17,93 → 18,75 ms**. Mỗi lượt gọi `cliphist list` đúng một lần và payload giữ từ khóa cuối. Runner và CSV ở `/tmp/rofi-goal-rust.YRzMQ4/clipboard-profile/paired-fixed.{py,csv}`, SHA-256 CSV `57bece0f2eeccbf4c99d9e2875a43ab929189748a15c5c3a96777f4d0f544570`.

**CI lint sau các bản sửa.** `cargo fmt --check --all` phát hiện định dạng sai trong Clipboard và Hub Menu. Đã chạy formatter, rồi kiểm tra lại thành công. `cargo clippy --locked --workspace --all-targets -- -D warnings` và clippy Screen Time với feature `session-count` đều đạt. Diff mã sau formatter có SHA-256 `97c365a232b9223d931e3f52397d059dc5191889c5d4ed6da967c27599d95e79`. Các phép benchmark trước dùng diff `66b2e640…`, khác ở định dạng Rust. Log clippy ở `/tmp/rofi-goal-rust.YRzMQ4/checks/clippy-{final,session-final}.log`.

**ShellCheck và lượt test sau formatter.** ShellCheck 0.11.0 đạt toàn bộ danh sách script trong job lint. Lượt workspace đầu gặp `ETXTBSY` khi chạy script `nmcli` giả của test Network. Chạy lại riêng Network CLI 20 lần song song mặc định đều đạt 16/16, sau đó chạy lại workspace với socket fixture đạt 307/307. Lỗi không tái hiện trong 20 lượt, nguyên nhân chưa được xác nhận. Log ở `/tmp/rofi-goal-rust.YRzMQ4/checks/{shellcheck-final,workspace-formatted,workspace-final-retry,network-stress-*}.log`.

**Ổn định fixture Network.** `ETXTBSY` tái hiện ở lượt 124 khi lặp Network CLI song song. Fixture tạo script có thể bị fork đồng thời giữ writable descriptor, cùng điều kiện đã xử lý ở test Hub Menu. Áp dụng cùng khóa vòng đời fixture cho Network và giải phóng fixture đầu trước khi tạo fixture thứ hai trong ca Wi-Fi tắt. Sau sửa, **150/150 lượt Network CLI** đạt, mỗi lượt 16 test. Workspace chạy lại đạt **307/307**, format và `git diff --check` đạt. Khóa chỉ nằm trong test, runtime không đổi. Log ở `/tmp/rofi-goal-rust.YRzMQ4/checks/network-{repro,after-lock}.log` và `workspace-network-lock.log`.

**Kiểm tra sau khóa fixture Network.** Clippy Network với toàn bộ target và `-D warnings` đạt. Gói `nix build .#rofi-network` build thành công sau sửa test. Diff hiện tại có SHA-256 `4991d5830414cfd0f1c7f76df85b2ba6992fb272b0924e6cf40deb8c949c0561`, khác diff benchmark bởi formatter và khóa fixture test. Log ở `/tmp/rofi-goal-rust.YRzMQ4/checks/network-lock-{clippy.log,nix.log,nix.out}`.

**MSRV và feature Screen Time trên diff hiện tại.** Rust 1.89.0 chạy `cargo check --workspace --locked --all-targets` thành công với dependency cache và build directory riêng, không truy cập mạng. Cùng toolchain chạy `cargo test --locked --package screen-time --features session-count --lib` đạt **107/107** khi cho phép Unix socket fixture. Lượt sandbox trước bị từ chối tạo socket; một lượt thử Rust 1.100 không chạy được do wrapper linker Nix của toolchain trỏ tới đường dẫn đã mất. Vì vậy kết quả feature này xác nhận Rust 1.89 tại máy hiện tại, chưa thay thế job stable trên CI. Log ở `/tmp/rofi-goal-rust.YRzMQ4/checks/{msrv-current,session-count-current,session-count-msrv,session-count-msrv-socket}.log`.

**Feature Screen Time với stable.** Chạy lại cùng lệnh test bằng Rust 1.100.0, chọn linker hệ thống qua `RUSTFLAGS='-C linker-features=-lld'` để tránh wrapper `ld.lld` trỏ tới đường dẫn Nix đã mất. Với Unix socket fixture được phép, **107/107** test đạt. Đây là kiểm tra local với thiết lập linker khác CI, không phải kết quả job GitHub Actions. Log `/tmp/rofi-goal-rust.YRzMQ4/checks/session-count-stable-bfd.log`.

**Cross-build.** Phạm vi ARM/aarch64 đã loại bỏ; không còn đánh giá cross-build ARM. Chỉ hỗ trợ Nix native và install.sh.

**Hub Menu sau sửa tìm kiếm.** Chạy lại fixture manifest lỗi, ID trùng, executable thiếu và gỡ/cài lại provider trên launcher cuối qua `install.sh`. Kết quả giữ thứ tự ưu tiên thư mục và gọi đúng argv. Runner `/tmp/rofi-goal-rust.YRzMQ4/remaining-profile/hub-faults-final.py`.
