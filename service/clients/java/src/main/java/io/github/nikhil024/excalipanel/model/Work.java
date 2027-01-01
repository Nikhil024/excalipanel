// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A session of an agent. All times are in milliseconds since 1970. */
public final class Work extends Thing {
    /** What the agent calls itself. */
    public String agent() {
        return read("agent", String.class);
    }

    public Work agent(String value) {
        put("agent", value);
        return this;
    }

    /** Whether it asked that nobody else works there. */
    public Boolean alone() {
        return read("alone", Boolean.class);
    }

    public Work alone(Boolean value) {
        put("alone", value);
        return this;
    }

    /** When it was last heard of. */
    public Long beat() {
        return read("beat", Long.class);
    }

    public Work beat(Long value) {
        put("beat", value);
        return this;
    }

    public Long begun() {
        return read("begun", Long.class);
    }

    public Work begun(Long value) {
        put("begun", value);
        return this;
    }

    /** Whose key or sign-in it works with. Nothing for one on this computer. */
    public String by() {
        return read("by", String.class);
    }

    public Work by(String value) {
        put("by", value);
        return this;
    }

    /** What it decided and noted. */
    public List<Named> decisions() {
        return readList("decisions", Named.class);
    }

    public Work decisions(List<Named> value) {
        put("decisions", value);
        return this;
    }

    public Long ended() {
        return read("ended", Long.class);
    }

    public Work ended(Long value) {
        put("ended", value);
        return this;
    }

    /** Files or folders, from the top of their repository on. */
    public List<String> files() {
        return readList("files", String.class);
    }

    public Work files(List<String> value) {
        put("files", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Work id(String value) {
        put("id", value);
        return this;
    }

    /** What's still to be done. */
    public List<String> left() {
        return readList("left", String.class);
    }

    public Work left(List<String> value) {
        put("left", value);
        return this;
    }

    public List<Named> memories() {
        return readList("memories", Named.class);
    }

    public Work memories(List<Named> value) {
        put("memories", value);
        return this;
    }

    /** What it works on, with the names they had then. */
    public List<Named> objects() {
        return readList("objects", Named.class);
    }

    public Work objects(List<Named> value) {
        put("objects", value);
        return this;
    }

    /** The proposal that it made. Left out for everybody who can't see that one. */
    public Named proposal() {
        return read("proposal", Named.class);
    }

    public Work proposal(Named value) {
        put("proposal", value);
        return this;
    }

    public WorkState state() {
        return read("state", WorkState.class);
    }

    public Work state(WorkState value) {
        put("state", value);
        return this;
    }

    /** What came of it. Markdown. */
    public String summary() {
        return read("summary", String.class);
    }

    public Work summary(String value) {
        put("summary", value);
        return this;
    }

    /** What it's about to do. */
    public String task() {
        return read("task", String.class);
    }

    public Work task(String value) {
        put("task", value);
        return this;
    }
}
