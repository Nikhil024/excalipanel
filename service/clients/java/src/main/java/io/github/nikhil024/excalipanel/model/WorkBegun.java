// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A session that began, with what to know for it. */
public final class WorkBegun extends Thing {
    public TaskBriefing briefing() {
        return read("briefing", TaskBriefing.class);
    }

    public WorkBegun briefing(TaskBriefing value) {
        put("briefing", value);
        return this;
    }

    public Work session() {
        return read("session", Work.class);
    }

    public WorkBegun session(Work value) {
        put("session", value);
        return this;
    }
}
