// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class RunsAgainstCluster extends Thing {
    public ClusterSeenBy by() {
        return read("by", ClusterSeenBy.class);
    }

    public RunsAgainstCluster by(ClusterSeenBy value) {
        put("by", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public RunsAgainstCluster name(String value) {
        put("name", value);
        return this;
    }

    public Long time() {
        return read("time", Long.class);
    }

    public RunsAgainstCluster time(Long value) {
        put("time", value);
        return this;
    }
}
