# FluxCopy

빠르고, 검증되고, 중단돼도 이어서 복사하는 파일 복사 도구입니다. (1단계: 명령줄 엔진)

## 지금 되는 것

- **저장장치에 맞춘 병렬 복사**: SSD는 여러 파일을 동시에, HDD는 한 줄로 순서대로 복사합니다.
- **해시 검증**: 복사한 파일을 다시 읽어 원본 해시와 비교합니다. 기본값 `auto`는 대상이 USB·SD 카드·HDD·네트워크 드라이브(또는 판별 불가)면 `xxh3`로 검증하고, 같은 PC의 SSD면 검증하지 않습니다. `--verify none|xxh3|blake3|sha256`으로 직접 정할 수 있습니다.
- **이어받기 안전장치**: 남은 `.fluxpart` 조각은 검증 설정과 관계없이 원본 앞부분과 바이트 단위로 비교한 뒤에만 이어 씁니다.
- **이어받기 (8 MiB 이상 파일)**: `이름.fluxpart`로 쓰고, 검증이 끝나야 원래 이름으로 바꿉니다. 중단되면 끊긴 지점부터 이어 씁니다. 남은 조각이 원본과 다르면 처음부터 다시 복사합니다.
- **작은 파일 (8 MiB 미만)**: 임시 파일+이름 바꾸기가 복사보다 비싸서(측정: 파일당 약 0.9 ms) OS 복사 함수로 바로 씁니다.
- **작업 일지**: `%LOCALAPPDATA%\FluxCopy\journals`에 작업 시작 시각과 끝난 파일을 기록합니다. 중단된 작업을 다시 실행하면, 이미 끝난 파일(크기·수정 시각 일치)은 건너뛰고, 이 작업이 쓰다 만 파일(수정 시각이 작업 시작 이후)은 충돌 모드와 관계없이 다시 복사합니다. 작업이 실패 없이 끝나면 일지를 지웁니다.
- **큰 파일 파이프라인**: 16 MiB 이상 파일은 읽기와 쓰기를 다른 스레드에서 동시에 합니다.
- **잠긴 파일 재시도**, **제외 규칙**(`-x "*.tmp"`), **수정 시각 보존**, **JSON 보고서**(`--json`)를 지원합니다.

## 사용법

```powershell
cargo build --release
.\target\release\fluxcopy.exe copy D:\Photos E:\Backup
.\target\release\fluxcopy.exe copy D:\a.iso D:\work E:\Backup --verify blake3 --on-conflict newer
.\target\release\fluxcopy.exe copy D:\Photos D:\Archive --verify xxh3   # 같은 SSD라도 검증 강제
.\target\release\fluxcopy.exe hash D:\a.iso --algo sha256
```

종료 코드: 0 성공, 1 일부 파일 실패, 2 작업 자체 오류.

## 개발

```powershell
cargo test
.\scripts\bench.ps1        # 탐색기 계열(Copy-Item)·robocopy와 속도 비교
```

## 알려진 성능 특성

- Windows Defender 실시간 보호가 켜져 있으면, 방금 쓴 파일을 검증하려고 다시 열 때 검사가 끼어들어 작은 파일 하나당 약 3 ms가 더 듭니다. 64 KiB 파일 2만 개 기준 검증 없이 약 4초, xxh3 검증 시 약 16초입니다(robocopy /MT:16은 검증 없이 약 2.4초).
- 개발용 측정 도구: `cargo run --release --example probe -- <작은 파일 폴더> <임시 폴더>`

## 아직 안 되는 것 (다음 단계)

- Windows 캐시를 거치지 않는 직접 쓰기(unbuffered I/O). 지금은 검증 시 다시 읽는 데이터가 OS 캐시에서 올 수 있습니다.
- 사용 중인 파일 복사(VSS), 긴 경로·드라이브 루트 복사, NTFS 권한(ACL)·대체 스트림 복사
- GUI, 탐색기 오른쪽 클릭 메뉴, 폴더 동기화, 예약 백업

## 라이선스

GPL-3.0-or-later ([LICENSE](LICENSE))
