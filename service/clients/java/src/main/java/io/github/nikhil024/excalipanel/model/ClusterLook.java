// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What was found at one look at one place. */
public final class ClusterLook extends Thing {
    public ClusterSeenBy by() {
        return read("by", ClusterSeenBy.class);
    }

    public ClusterLook by(ClusterSeenBy value) {
        put("by", value);
        return this;
    }

    /** What the cluster is called. A later look at the same one in the same environment takes the place of this. */
    public String cluster() {
        return read("cluster", String.class);
    }

    public ClusterLook cluster(String value) {
        put("cluster", value);
        return this;
    }

    public String environment() {
        return read("environment", String.class);
    }

    public ClusterLook environment(String value) {
        put("environment", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public ClusterLook id(String value) {
        put("id", value);
        return this;
    }

    /** Whether there was more than is kept. */
    public Boolean more() {
        return read("more", Boolean.class);
    }

    public ClusterLook more(Boolean value) {
        put("more", value);
        return this;
    }

    public List<RunningThing> things() {
        return readList("things", RunningThing.class);
    }

    public ClusterLook things(List<RunningThing> value) {
        put("things", value);
        return this;
    }

    /** In milliseconds since 1970. */
    public Long time() {
        return read("time", Long.class);
    }

    public ClusterLook time(Long value) {
        put("time", value);
        return this;
    }
}
