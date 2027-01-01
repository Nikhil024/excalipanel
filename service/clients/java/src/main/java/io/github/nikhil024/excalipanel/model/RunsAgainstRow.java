// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class RunsAgainstRow extends Thing {
    public List<RunningDifference> differences() {
        return readList("differences", RunningDifference.class);
    }

    public RunsAgainstRow differences(List<RunningDifference> value) {
        put("differences", value);
        return this;
    }

    public RunningHealth health() {
        return read("health", RunningHealth.class);
    }

    public RunsAgainstRow health(RunningHealth value) {
        put("health", value);
        return this;
    }

    /** Why it's left out. */
    public String left() {
        return read("left", String.class);
    }

    public RunsAgainstRow left(String value) {
        put("left", value);
        return this;
    }

    /** Which object it is, with the names of what it's in. */
    public Named object() {
        return read("object", Named.class);
    }

    public RunsAgainstRow object(Named value) {
        put("object", value);
        return this;
    }

    public Long ready() {
        return read("ready", Long.class);
    }

    public RunsAgainstRow ready(Long value) {
        put("ready", value);
        return this;
    }

    /** Somebody said what it is. Otherwise it's known by its name. */
    public Boolean said() {
        return read("said", Boolean.class);
    }

    public RunsAgainstRow said(Boolean value) {
        put("said", value);
        return this;
    }

    public RunningStanding standing() {
        return read("standing", RunningStanding.class);
    }

    public RunsAgainstRow standing(RunningStanding value) {
        put("standing", value);
        return this;
    }

    /** What runs, each as `namespace/kind/name`. */
    public List<String> things() {
        return readList("things", String.class);
    }

    public RunsAgainstRow things(List<String> value) {
        put("things", value);
        return this;
    }

    public String version() {
        return read("version", String.class);
    }

    public RunsAgainstRow version(String value) {
        put("version", value);
        return this;
    }

    public Long wanted() {
        return read("wanted", Long.class);
    }

    public RunsAgainstRow wanted(Long value) {
        put("wanted", value);
        return this;
    }
}
