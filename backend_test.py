#!/usr/bin/env python3
"""
Backend API Testing Suite for Multi-Tenant API Gateway
Tests the temporary Python FastAPI server while Rust backend compiles
"""

import requests
import json
import sys
from typing import Dict, Any
import time

# Configuration
EXTERNAL_URL = "https://multi-tenant-api-1.preview.emergentagent.com"
LOCAL_URL = "http://localhost:8001"
TEST_CREDENTIALS = {
    "email": "admin@gateway.local",
    "password": "admin123"
}

class APITester:
    def __init__(self, base_url: str, test_name: str = ""):
        self.base_url = base_url
        self.test_name = test_name
        self.session = requests.Session()
        self.session.headers.update({
            'Content-Type': 'application/json',
            'User-Agent': 'API-Gateway-Test-Suite/1.0'
        })
        self.test_results = []
        
    def log_test(self, test_name: str, success: bool, details: str = "", response_data: Any = None):
        """Log test results"""
        full_test_name = f"{self.test_name} - {test_name}" if self.test_name else test_name
        result = {
            "test": full_test_name,
            "success": success,
            "details": details,
            "response_data": response_data
        }
        self.test_results.append(result)
        status = "✅ PASS" if success else "❌ FAIL"
        print(f"{status} {full_test_name}")
        if details:
            print(f"    Details: {details}")
        if not success and response_data:
            print(f"    Response: {response_data}")
        print()

    def test_health_endpoint(self):
        """Test the health check endpoint"""
        try:
            response = self.session.get(f"{self.base_url}/health", timeout=10)
            
            if response.status_code == 200:
                data = response.json()
                expected_fields = ["status", "database", "redis", "uptime", "version"]
                missing_fields = [field for field in expected_fields if field not in data]
                
                if missing_fields:
                    self.log_test(
                        "Health Endpoint - Response Structure", 
                        False, 
                        f"Missing fields: {missing_fields}",
                        data
                    )
                else:
                    self.log_test(
                        "Health Endpoint - Response Structure", 
                        True, 
                        f"All required fields present: {list(data.keys())}"
                    )
                    
                # Check if services are healthy
                if data.get("status") == "healthy":
                    self.log_test(
                        "Health Endpoint - System Status", 
                        True, 
                        f"System status: {data['status']}"
                    )
                else:
                    self.log_test(
                        "Health Endpoint - System Status", 
                        False, 
                        f"System not healthy: {data.get('status', 'unknown')}"
                    )
            else:
                self.log_test(
                    "Health Endpoint - HTTP Status", 
                    False, 
                    f"Expected 200, got {response.status_code}",
                    response.text[:200] if hasattr(response, 'text') else str(response)
                )
                
        except requests.exceptions.RequestException as e:
            self.log_test(
                "Health Endpoint - Connection", 
                False, 
                f"Connection error: {str(e)}"
            )

    def test_authentication_valid(self):
        """Test authentication with valid credentials"""
        try:
            response = self.session.post(
                f"{self.base_url}/api/auth/login",
                json=TEST_CREDENTIALS,
                timeout=10
            )
            
            if response.status_code == 200:
                data = response.json()
                expected_fields = ["access_token", "refresh_token", "expires_in", "user", "realm"]
                missing_fields = [field for field in expected_fields if field not in data]
                
                if missing_fields:
                    self.log_test(
                        "Authentication - Valid Login Response Structure", 
                        False, 
                        f"Missing fields: {missing_fields}",
                        data
                    )
                else:
                    self.log_test(
                        "Authentication - Valid Login Response Structure", 
                        True, 
                        "All required fields present in login response"
                    )
                    
                # Validate user object structure
                user = data.get("user", {})
                user_fields = ["id", "username", "email", "roles"]
                missing_user_fields = [field for field in user_fields if field not in user]
                
                if missing_user_fields:
                    self.log_test(
                        "Authentication - User Object Structure", 
                        False, 
                        f"Missing user fields: {missing_user_fields}",
                        user
                    )
                else:
                    self.log_test(
                        "Authentication - User Object Structure", 
                        True, 
                        f"User object valid: {user.get('email')}"
                    )
                    
                # Validate realm object structure
                realm = data.get("realm", {})
                realm_fields = ["id", "name", "display_name"]
                missing_realm_fields = [field for field in realm_fields if field not in realm]
                
                if missing_realm_fields:
                    self.log_test(
                        "Authentication - Realm Object Structure", 
                        False, 
                        f"Missing realm fields: {missing_realm_fields}",
                        realm
                    )
                else:
                    self.log_test(
                        "Authentication - Realm Object Structure", 
                        True, 
                        f"Realm object valid: {realm.get('name')}"
                    )
                    
            else:
                self.log_test(
                    "Authentication - Valid Login HTTP Status", 
                    False, 
                    f"Expected 200, got {response.status_code}",
                    response.text[:200] if hasattr(response, 'text') else str(response)
                )
                
        except requests.exceptions.RequestException as e:
            self.log_test(
                "Authentication - Valid Login Connection", 
                False, 
                f"Connection error: {str(e)}"
            )

    def test_authentication_invalid(self):
        """Test authentication with invalid credentials"""
        invalid_credentials = {
            "email": "invalid@test.com",
            "password": "wrongpassword"
        }
        
        try:
            response = self.session.post(
                f"{self.base_url}/api/auth/login",
                json=invalid_credentials,
                timeout=10
            )
            
            if response.status_code == 401:
                self.log_test(
                    "Authentication - Invalid Login Error Handling", 
                    True, 
                    "Correctly returned 401 for invalid credentials"
                )
            else:
                self.log_test(
                    "Authentication - Invalid Login Error Handling", 
                    False, 
                    f"Expected 401, got {response.status_code}",
                    response.text[:200] if hasattr(response, 'text') else str(response)
                )
                
        except requests.exceptions.RequestException as e:
            self.log_test(
                "Authentication - Invalid Login Connection", 
                False, 
                f"Connection error: {str(e)}"
            )

    def test_cors_configuration(self):
        """Test CORS configuration"""
        try:
            # Test preflight request
            response = self.session.options(
                f"{self.base_url}/api/auth/login",
                headers={
                    'Origin': 'http://localhost:3000',
                    'Access-Control-Request-Method': 'POST',
                    'Access-Control-Request-Headers': 'Content-Type'
                },
                timeout=10
            )
            
            cors_headers = {
                'Access-Control-Allow-Origin': response.headers.get('Access-Control-Allow-Origin'),
                'Access-Control-Allow-Methods': response.headers.get('Access-Control-Allow-Methods'),
                'Access-Control-Allow-Headers': response.headers.get('Access-Control-Allow-Headers')
            }
            
            if any(cors_headers.values()):
                self.log_test(
                    "CORS Configuration", 
                    True, 
                    f"CORS headers present: {cors_headers}"
                )
            else:
                self.log_test(
                    "CORS Configuration", 
                    False, 
                    "No CORS headers found in response"
                )
                
        except requests.exceptions.RequestException as e:
            self.log_test(
                "CORS Configuration", 
                False, 
                f"Connection error: {str(e)}"
            )

    def test_root_endpoint(self):
        """Test the root endpoint for system information"""
        try:
            response = self.session.get(f"{self.base_url}/", timeout=10)
            
            if response.status_code == 200:
                data = response.json()
                if "message" in data and "status" in data:
                    self.log_test(
                        "Root Endpoint", 
                        True, 
                        f"System info available: {data.get('message')}"
                    )
                else:
                    self.log_test(
                        "Root Endpoint", 
                        False, 
                        "Missing expected fields in root response",
                        data
                    )
            else:
                self.log_test(
                    "Root Endpoint", 
                    False, 
                    f"Expected 200, got {response.status_code}",
                    response.text[:200] if hasattr(response, 'text') else str(response)
                )
                
        except requests.exceptions.RequestException as e:
            self.log_test(
                "Root Endpoint", 
                False, 
                f"Connection error: {str(e)}"
            )

    def run_all_tests(self):
        """Run all backend tests"""
        print("=" * 60)
        print(f"TESTING: {self.test_name}")
        print("=" * 60)
        print(f"Backend URL: {self.base_url}")
        print(f"Test credentials: {TEST_CREDENTIALS['email']}")
        print("=" * 60)
        print()
        
        # Run all tests
        self.test_health_endpoint()
        self.test_authentication_valid()
        self.test_authentication_invalid()
        self.test_cors_configuration()
        self.test_root_endpoint()
        
        return self.test_results

def main():
    """Main test execution"""
    print("=" * 80)
    print("MULTI-TENANT API GATEWAY - COMPREHENSIVE BACKEND TESTING SUITE")
    print("=" * 80)
    print()
    
    all_results = []
    
    # Test local server
    print("🔍 Testing Local Server (Direct Connection)")
    local_tester = APITester(LOCAL_URL, "Local Server")
    local_results = local_tester.run_all_tests()
    all_results.extend(local_results)
    
    print("\n" + "=" * 80)
    print()
    
    # Test external server
    print("🌐 Testing External Server (Production URL)")
    external_tester = APITester(EXTERNAL_URL, "External Server")
    external_results = external_tester.run_all_tests()
    all_results.extend(external_results)
    
    # Overall Summary
    print("\n" + "=" * 80)
    print("OVERALL TEST SUMMARY")
    print("=" * 80)
    
    passed = sum(1 for result in all_results if result["success"])
    total = len(all_results)
    
    print(f"Total Tests: {total}")
    print(f"Passed: {passed}")
    print(f"Failed: {total - passed}")
    print(f"Success Rate: {(passed/total)*100:.1f}%")
    print()
    
    # Critical vs Non-Critical Analysis
    critical_tests = [r for r in all_results if "Authentication" in r["test"]]
    critical_passed = sum(1 for r in critical_tests if r["success"])
    
    print(f"Critical Tests (Authentication): {critical_passed}/{len(critical_tests)} passed")
    
    # Failed tests details
    failed_tests = [result for result in all_results if not result["success"]]
    if failed_tests:
        print("\nFAILED TESTS:")
        for test in failed_tests:
            print(f"❌ {test['test']}: {test['details']}")
    else:
        print("\n🎉 ALL TESTS PASSED!")
        
    print("=" * 80)
    
    # Determine overall success - critical tests must pass
    critical_success = critical_passed == len(critical_tests)
    overall_success = critical_success and (passed/total) >= 0.7  # 70% pass rate
    
    print(f"\n🎯 BACKEND STATUS: {'✅ WORKING' if overall_success else '❌ ISSUES FOUND'}")
    
    if not overall_success:
        print("⚠️  Critical issues detected that need attention")
    
    # Exit with appropriate code
    sys.exit(0 if overall_success else 1)

if __name__ == "__main__":
    main()