// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What runs in an environment held against the model, for programs. */
public final class RunsAgainstModel extends Thing {
    public List<RunsAgainstCluster> clusters() {
        return readList("clusters", RunsAgainstCluster.class);
    }

    public RunsAgainstModel clusters(List<RunsAgainstCluster> value) {
        put("clusters", value);
        return this;
    }

    public Map<String, Long> counts() {
        return readMap("counts", Long.class);
    }

    public RunsAgainstModel counts(Map<String, Long> value) {
        put("counts", value);
        return this;
    }

    public Named environment() {
        return read("environment", Named.class);
    }

    public RunsAgainstModel environment(Named value) {
        put("environment", value);
        return this;
    }

    /** There was more than is kept. */
    public Boolean more() {
        return read("more", Boolean.class);
    }

    public RunsAgainstModel more(Boolean value) {
        put("more", value);
        return this;
    }

    public List<RunsAgainstRow> rows() {
        return readList("rows", RunsAgainstRow.class);
    }

    public RunsAgainstModel rows(List<RunsAgainstRow> value) {
        put("rows", value);
        return this;
    }

    /** When it was looked at: the look that's longest ago. */
    public Long time() {
        return read("time", Long.class);
    }

    public RunsAgainstModel time(Long value) {
        put("time", value);
        return this;
    }
}
