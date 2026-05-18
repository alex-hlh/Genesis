#!/usr/bin/env python3
"""Genesis Core — 集成测试
验证完整链路：HTTP JSON-RPC → EventBus → Worker
"""
import json
import os
import signal
import subprocess
import sys
import time
import urllib.request

BINARY = "./target/debug/genesis-core"
RPC_URL = "http://127.0.0.1:7788/rpc"
STARTUP_WAIT = 5  # seconds


def rpc_call(method: str, params: dict = None) -> dict:
    """发送 JSON-RPC 请求，返回响应体。"""
    body = json.dumps({
        "jsonrpc": "2.0",
        "id": 1,
        "method": method,
        "params": params or {},
    }).encode()
    req = urllib.request.Request(
        RPC_URL,
        data=body,
        headers={"Content-Type": "application/json"},
        method="POST",
    )
    try:
        resp = urllib.request.urlopen(req, timeout=5)
        return json.loads(resp.read().decode())
    except Exception as e:
        return {"error": str(e)}


def test_core_ping():
    """验证核心 RPC 连通性。"""
    resp = rpc_call("core.ping")
    assert resp.get("result") == "pong", f"expected pong, got {resp}"
    print("  ✅ core.ping → pong")


def test_core_status():
    """验证状态接口返回版本信息。"""
    resp = rpc_call("core.status")
    result = resp.get("result", {})
    assert "version" in result, f"missing version in {resp}"
    print(f"  ✅ core.status → version={result['version']}")


def test_connector_list():
    """验证连接器注册表。"""
    resp = rpc_call("connector.list")
    result = resp.get("result", [])
    print(f"  ✅ connector.list → {len(result)} provider(s): {result}")


def test_unknown_method():
    """验证未知方法返回错误码。"""
    resp = rpc_call("nonexistent.method")
    error = resp.get("error", {})
    assert error.get("code") == -32601, f"expected -32601, got {resp}"
    print("  ✅ nonexistent.method → -32601 Method not found")


def run_all():
    print("\n🔍 Genesis Core Integration Test")
    print("=" * 50)
    tests = [
        ("core.ping", test_core_ping),
        ("core.status", test_core_status),
        ("connector.list", test_connector_list),
        ("unknown method", test_unknown_method),
    ]
    passed = 0
    failed = 0
    for name, fn in tests:
        try:
            fn()
            passed += 1
        except AssertionError as e:
            print(f"  ❌ {name} — {e}")
            failed += 1
        except Exception as e:
            print(f"  ❌ {name} — unexpected error: {e}")
            failed += 1
    print(f"\n{'=' * 50}")
    print(f"Results: {passed} passed, {failed} failed")
    return failed == 0


def main():
    # 1. 编译
    print("🔨 Building genesis-core...")
    result = subprocess.run(
        ["cargo", "build", "--bin", "genesis-core"],
        capture_output=True, text=True,
    )
    if result.returncode != 0:
        print(f"❌ Build failed:\n{result.stderr}")
        sys.exit(1)
    print("✅ Build successful")

    # 2. 启动进程
    print(f"🚀 Starting {BINARY}...")
    proc = subprocess.Popen(
        [BINARY],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
    )

    # 3. 等待就绪
    print(f"⏳ Waiting {STARTUP_WAIT}s for startup...")
    time.sleep(STARTUP_WAIT)

    # 4. 检查进程存活
    if proc.poll() is not None:
        print(f"❌ Process exited early with code {proc.returncode}")
        sys.exit(1)

    # 5. 运行测试
    try:
        success = run_all()
    finally:
        # 6. 优雅关闭
        print("\n🛑 Sending SIGTERM...")
        if sys.platform == "win32":
            proc.terminate()
        else:
            os.kill(proc.pid, signal.SIGTERM)
        try:
            proc.wait(timeout=5)
            print("✅ Process exited gracefully")
        except subprocess.TimeoutExpired:
            print("⚠️  Force killing...")
            proc.kill()
            proc.wait()
        # 打印最后 20 行日志
        if proc.stdout:
            lines = proc.stdout.read().decode().splitlines()
            print("\n📋 Last 20 log lines:")
            for line in lines[-20:]:
                print(f"  {line}")

    sys.exit(0 if success else 1)


if __name__ == "__main__":
    main()
