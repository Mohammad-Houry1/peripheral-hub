import React from "react";
import { Alert, Button } from "@mantine/core";
import { CircleAlert } from "lucide-react";
// Keeps a crash in one page from blanking the whole window, title bar included.
export default class ErrorBoundary extends React.Component {
  state = { error: null };
  static getDerivedStateFromError(error) {
    return { error };
  }
  render() {
    if (!this.state.error) return this.props.children;
    return (
      <Alert
        color="red"
        icon={<CircleAlert size={18} />}
        title="This page stopped working"
      >
        <p>{String(this.state.error)}</p>
        <Button
          variant="default"
          size="xs"
          onClick={() => this.setState({ error: null })}
        >
          Try again
        </Button>
      </Alert>
    );
  }
}
