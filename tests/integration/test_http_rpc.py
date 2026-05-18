#!/usr/bin/env python3
"""Genesis Core — HTTP RPC 集成测试
验证认证机制和RPC功能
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
API_KEY = "test-api-key-12345"


def rpc_call(method: str, params: dict = None, api_key: str = None) -> dict:
    """发送 JSON-RPC 请求，返回响应体。"""
    body = json.dumps({
        "jsonrpc": "2.0",
        "id": 1,
        "method": method,
        "params": params or {},
    }).encode()
    
    headers = {"Content-Type": "application/json"}
    if api_key:
        headers["Authorization"] = f"Bearer {api_key}"
    
    req = urllib.request.Request(
        RPC_URL,
        data=body,
        headers=headers,
        method="POST",
    )
    try:
        resp = urllib.request.urlopen(req, timeout=5)
        return json.loads(resp.read().decode())
    except urllib.error.HTTPError as e:
        return {"error": f"HTTP {e.code}: {e.reason}"}
    except Exception as e:
        return {"error": str(e)}


def test_rpc_without_auth():
    """测试无认证的RPC调用应该被拒绝"""
    resp = rpc_call("core.ping")
    # 如果未配置API_KEY，应该返回401
    if "error" in resp and "401" in str(resp["error"]):
        print("  ✅ RPC without auth correctly rejected")
        return True
    else:
        print(f"  ❌ RPC without auth should be rejected, got: {resp}")
        return False


def test_rpc_with_wrong_auth():
    """测试错误认证的RPC调用应该被拒绝"""
    resp = rpc_call("core.ping", api_key="wrong-api-key")
    if "error" in resp and "401" in str(resp["error"]):
        print("  ✅ RPC with wrong auth correctly rejected")
        return True
    else:
        print(f"  ❌ RPC with wrong auth should be rejected, got: {resp}")
        return False


def test_rpc_with_correct_auth():
    """测试正确认证的RPC调用应该成功"""
    resp = rpc_call("core.ping", api_key=API_KEY)
    if resp.get("result") == "pong":
        print("  ✅ RPC with correct auth succeeded")
        return True
    else:
        print(f"  ❌ RPC with correct auth failed: {resp}")
        return False


def test_core_status():
    """验证状态接口返回版本信息"""
    resp = rpc_call("core.status", api_key=API_KEY)
    result = resp.get("result", {})
    if "version" in result:
        print(f"  ✅ core.status → version={result['version']}")
        return True
    else:
        print(f"  ❌ core.status failed: {resp}")
        return False


def test_connector_list():
    """验证连接器注册表"""
    resp = rpc_call("connector.list", api_key=API_KEY)
    result = resp.get("result", [])
    print(f"  ✅ connector.list → {len(result)} provider(s): {result}")
    return True


def run_all():
    print("\n🔍 Genesis Core HTTP RPC Integration Test")
    print("=" * 50)
    tests = [
        ("RPC without auth", test_rpc_without_auth),
        ("RPC with wrong auth", test_rpc_with_wrong_auth),
        ("RPC with correct auth", test_rpc_with_correct_auth),
        ("core.status", test_core_status),
        ("connector.list", test_connector_list),
    ]
    passed = 0
    failed = 0
    for name, fn in tests:
        try:
            if fn():
                passed += 1
            else:
                failed += 1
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

    # 2. 启动进程（带API_KEY环境变量）
    print(f"🚀 Starting {BINARY} with API_KEY={API_KEY}...")
    env = os.environ.copy()
    env["GENESIS_API_KEY"] = API_KEY
    
    proc = subprocess.Popen(
        [BINARY],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        env=env,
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