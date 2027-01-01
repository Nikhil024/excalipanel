// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What an agent says at the end. */
public final class WorkResult extends Thing {
    /** The ids of memories that turned out to be right. They're confirmed by that. */
    public List<String> confirmed() {
        return readList("confirmed", String.class);
    }

    public WorkResult confirmed(List<String> value) {
        put("confirmed", value);
        return this;
    }

    /** The ids of decisions that it made. */
    public List<String> decisions() {
        return readList("decisions", String.class);
    }

    public WorkResult decisions(List<String> value) {
        put("decisions", value);
        return this;
    }

    /** Whether it ended without coming to what was wanted. */
    public Boolean givenUp() {
        return read("givenUp", Boolean.class);
    }

    public WorkResult givenUp(Boolean value) {
        put("givenUp", value);
        return this;
    }

    /** What's still to be done, each in a line. */
    public List<String> left() {
        return readList("left", String.class);
    }

    public WorkResult left(List<String> value) {
        put("left", value);
        return this;
    }

    /** The ids of memories that it made. */
    public List<String> memories() {
        return readList("memories", String.class);
    }

    public WorkResult memories(List<String> value) {
        put("memories", value);
        return this;
    }

    /** The id of the proposal that it made. */
    public String proposal() {
        return read("proposal", String.class);
    }

    public WorkResult proposal(String value) {
        put("proposal", value);
        return this;
    }

    /** What came of it, in Markdown. It's kept at what it worked on. */
    public String summary() {
        return read("summary", String.class);
    }

    public WorkResult summary(String value) {
        put("summary", value);
        return this;
    }
}
