import { Button } from "@/components/ui/button";
function App() {
  return (
    <main className="p-8">
      <h1 className="text-2xl font-bold">OpenFeed</h1>
      <SaveButton />
    </main>
  );
}

export function SaveButton() {
  return <Button>Save changes</Button>;
}

export default App;
