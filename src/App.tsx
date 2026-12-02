import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

function App() {
  return <>
    <div className="flex flex-col dark:bg-stone-900 dark:text-white *:bg-stone-950 *:rounded-sm *:w-fit *:m-[0.5em] *:p-[0.5em] items-center">
      <input type="text" placeholder="Enter url"/>
      <button>Load audio</button>
    </div>
  </>
}

export default App;
