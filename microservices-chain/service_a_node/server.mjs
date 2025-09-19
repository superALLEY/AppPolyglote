import express from "express";
import axios from "axios";

const app = express();
app.use(express.json());

app.get("/ping", (req, res) => res.json({ status: "ok" }));

app.post("/stepA", async (req, res) => {
    const { message, trace } = req.body;
    const newMessage = message.toUpperCase();
    trace.push({
        service: "service-a",
        language: "JavaScript",
        info: { uppercased: true },
        timestamp: new Date().toISOString()
    });
    try {
        const response = await axios.post("http://127.0.0.1:9002/stepB", { message: newMessage, trace });
        res.json(response.data);
    } catch (err) {
        res.status(502).json({ error: "Service B unavailable", detail: err.message });
    }
});

app.listen(9001, () => console.log("Service A listening on port 9001"));
