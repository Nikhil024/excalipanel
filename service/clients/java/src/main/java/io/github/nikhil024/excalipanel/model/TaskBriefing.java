// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What one has to know for a task. */
public final class TaskBriefing extends Thing {
    public List<JsonNode> decisions() {
        return readList("decisions", JsonNode.class);
    }

    public TaskBriefing decisions(List<JsonNode> value) {
        put("decisions", value);
        return this;
    }

    /** Whether the objects were only found by the words of the task. */
    public Boolean foundByWords() {
        return read("found_by_words", Boolean.class);
    }

    public TaskBriefing foundByWords(Boolean value) {
        put("found_by_words", value);
        return this;
    }

    public List<JsonNode> memories() {
        return readList("memories", JsonNode.class);
    }

    public TaskBriefing memories(List<JsonNode> value) {
        put("memories", value);
        return this;
    }

    /** What it's about, with who owns each and where its code is. */
    public List<JsonNode> objects() {
        return readList("objects", JsonNode.class);
    }

    public TaskBriefing objects(List<JsonNode> value) {
        put("objects", value);
        return this;
    }

    /** Sessions of others that are on the same just now. */
    public List<JsonNode> others() {
        return readList("others", JsonNode.class);
    }

    public TaskBriefing others(List<JsonNode> value) {
        put("others", value);
        return this;
    }

    /** The same as a page of Markdown, for an agent. */
    public String page() {
        return read("page", String.class);
    }

    public TaskBriefing page(String value) {
        put("page", value);
        return this;
    }

    public List<JsonNode> rules() {
        return readList("rules", JsonNode.class);
    }

    public TaskBriefing rules(List<JsonNode> value) {
        put("rules", value);
        return this;
    }
}
