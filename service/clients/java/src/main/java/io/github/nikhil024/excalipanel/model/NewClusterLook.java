// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What was found, as it's told by a cluster or by another program. */
public final class NewClusterLook extends Thing {
    /** Where it's known from, if it's not a cluster that tells of itself. */
    public ClusterSeenBy by() {
        return read("by", ClusterSeenBy.class);
    }

    public NewClusterLook by(ClusterSeenBy value) {
        put("by", value);
        return this;
    }

    /** What the cluster is called. What it told before is replaced. */
    public String cluster() {
        return read("cluster", String.class);
    }

    public NewClusterLook cluster(String value) {
        put("cluster", value);
        return this;
    }

    /** The id or the name of an environment of the landscape. */
    public String environment() {
        return read("environment", String.class);
    }

    public NewClusterLook environment(String value) {
        put("environment", value);
        return this;
    }

    /** Whether there was more than is told. */
    public Boolean more() {
        return read("more", Boolean.class);
    }

    public NewClusterLook more(Boolean value) {
        put("more", value);
        return this;
    }

    public List<RunningThing> things() {
        return readList("things", RunningThing.class);
    }

    public NewClusterLook things(List<RunningThing> value) {
        put("things", value);
        return this;
    }

    /** When it was looked at, in milliseconds since 1970. Now if it isn't said. */
    public Long time() {
        return read("time", Long.class);
    }

    public NewClusterLook time(Long value) {
        put("time", value);
        return this;
    }
}
