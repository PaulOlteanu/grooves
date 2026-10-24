import { useEffect, useRef, useState } from "react";
import { useNavigate } from "react-router-dom";
import { login } from "../api";
import { useAuth } from "../contexts/auth";

enum LoginState {
  InProgress,
  Succeeded,
  Failed,
}

export default function LoginCallback() {
  const navigate = useNavigate();
  const { setToken } = useAuth();
  const [loginState, setLoginState] = useState(LoginState.InProgress);

  const failLogin = () => setLoginState(LoginState.Failed);

  const hasRun = useRef(false);

  useEffect(() => {
    if (hasRun.current) return;
    hasRun.current = true;

    const url = new URL(window.location.href);
    const params = new URLSearchParams(url.search);
    const code = params.get("code");

    if (!code) {
      failLogin();
      return;
    }

    async function finishAuth() {
      try {
        if (!code) {
          failLogin();
          return;
        }

        const apiToken = await login(code);

        localStorage.setItem("apiToken", apiToken);
        setToken(apiToken);
        setLoginState(LoginState.Succeeded);

        void navigate("/");
      } catch {
        failLogin();
      }
    }

    localStorage.removeItem("state");
    void finishAuth();
  }, [navigate, setToken]);

  let displayText = "";
  switch (loginState) {
    case LoginState.InProgress:
      displayText = "Login In Progress";
      break;

    case LoginState.Failed:
      displayText = "Login Failed D:";
      break;
  }

  return (
    <main>
      <div
        style={{
          display: "flex",
          justifyContent: "center",
          alignItems: "center",
        }}
      >
        <p>{displayText}</p>
      </div>
    </main>
  );
}
