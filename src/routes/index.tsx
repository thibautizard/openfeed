import { createFileRoute } from "@tanstack/react-router";
import { Button } from "@/components/ui/button";

export const Route = createFileRoute("/")({
  component: RouteComponent,
});

function RouteComponent() {
  return (
    <main className="p-8">
      <SaveButton />
    </main>
  );
}

function SaveButton() {
  return <Button>Save changes2</Button>;
}
