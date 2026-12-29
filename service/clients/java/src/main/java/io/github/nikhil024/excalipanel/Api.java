// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel;

import com.fasterxml.jackson.databind.JsonNode;
import io.github.nikhil024.excalipanel.model.*;
import java.util.List;
import java.util.Map;

/** Everything that can be asked for, in groups. Each answer has the revision of the landscape, if it's about one. */
public abstract class Api {
    abstract <T> Answer<T> one(Operation o, String[] places, Thing query, Object body, Options options, Class<T> gives);

    abstract <T> Iterable<T> all(Operation o, String[] places, Thing query, Options options, Class<T> item);

    record Operation(String method, String path, String body) {}

    public final CatalogApi catalog = new CatalogApi();
    public final ConnectionsApi connections = new ConnectionsApi();
    public final DecisionsApi decisions = new DecisionsApi();
    public final DomainsApi domains = new DomainsApi();
    public final DraftsApi drafts = new DraftsApi();
    public final LandscapeTechnologiesApi landscapeTechnologies = new LandscapeTechnologiesApi();
    public final ObjectsApi objects = new ObjectsApi();
    public final RevertsApi reverts = new RevertsApi();
    public final TagGroupsApi tagGroups = new TagGroupsApi();
    public final TagsApi tags = new TagsApi();
    public final TeamsApi teams = new TeamsApi();
    public final TechnologiesApi technologies = new TechnologiesApi();
    public final VersionsApi versions = new VersionsApi();

    public final class CatalogApi {

        /** Gives a technology that everybody can use. Needs a key that can read. */
        public Answer<CatalogTechnology> get(String technology) {
            return Api.this.one(new Operation("GET", "/technologies/{technology}", null), new String[] {technology}, null, null, Options.NONE, CatalogTechnology.class);
        }

        /** Gives a technology that everybody can use. Needs a key that can read. */
        public Answer<CatalogTechnology> get(String technology, Options options) {
            return Api.this.one(new Operation("GET", "/technologies/{technology}", null), new String[] {technology}, null, null, options, CatalogTechnology.class);
        }

        /** Lists the technologies that everybody can use, by name. Needs a key that can read. */
        public Answer<CatalogTechnologyPage> list() {
            return Api.this.one(new Operation("GET", "/technologies", null), new String[] {}, null, null, Options.NONE, CatalogTechnologyPage.class);
        }

        /** Lists the technologies that everybody can use, by name. Needs a key that can read. */
        public Answer<CatalogTechnologyPage> list(CatalogListQuery query) {
            return Api.this.one(new Operation("GET", "/technologies", null), new String[] {}, query, null, Options.NONE, CatalogTechnologyPage.class);
        }

        /** Lists the technologies that everybody can use, by name. Needs a key that can read. */
        public Answer<CatalogTechnologyPage> list(CatalogListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/technologies", null), new String[] {}, query, null, options, CatalogTechnologyPage.class);
        }

        /** Lists the technologies that everybody can use, by name. Needs a key that can read. */
        public Iterable<CatalogTechnology> all() {
            return Api.this.all(new Operation("GET", "/technologies", null), new String[] {}, null, Options.NONE, CatalogTechnology.class);
        }

        /** Lists the technologies that everybody can use, by name. Needs a key that can read. */
        public Iterable<CatalogTechnology> all(CatalogListQuery query) {
            return Api.this.all(new Operation("GET", "/technologies", null), new String[] {}, query, Options.NONE, CatalogTechnology.class);
        }

        /** Gives the picture of a technology that all organizations here have. Needs a key that can read. */
        public Answer<byte[]> picture(String technology) {
            return Api.this.one(new Operation("GET", "/technologies/{technology}/picture", null), new String[] {technology}, null, null, Options.NONE, byte[].class);
        }

        /** Gives the picture of a technology that all organizations here have. Needs a key that can read. */
        public Answer<byte[]> picture(String technology, Options options) {
            return Api.this.one(new Operation("GET", "/technologies/{technology}/picture", null), new String[] {technology}, null, null, options, byte[].class);
        }
    }

    public final class ConnectionsApi {

        /** Connects two objects. Needs a key that can write. */
        public Answer<Connection> create(String landscape, NewConnection body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/connections", "application/json"), new String[] {landscape}, null, body, Options.NONE, Connection.class);
        }

        /** Connects two objects. Needs a key that can write. */
        public Answer<Connection> create(String landscape, NewConnection body, ConnectionsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/connections", "application/json"), new String[] {landscape}, query, body, Options.NONE, Connection.class);
        }

        /** Connects two objects. Needs a key that can write. */
        public Answer<Connection> create(String landscape, NewConnection body, ConnectionsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/connections", "application/json"), new String[] {landscape}, query, body, options, Connection.class);
        }

        /** Gives a table with a row for each connection. Needs a key that can read. */
        public Answer<byte[]> csv(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections.csv", null), new String[] {landscape}, null, null, Options.NONE, byte[].class);
        }

        /** Gives a table with a row for each connection. Needs a key that can read. */
        public Answer<byte[]> csv(String landscape, ConnectionsCsvQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections.csv", null), new String[] {landscape}, query, null, Options.NONE, byte[].class);
        }

        /** Gives a table with a row for each connection. Needs a key that can read. */
        public Answer<byte[]> csv(String landscape, ConnectionsCsvQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections.csv", null), new String[] {landscape}, query, null, options, byte[].class);
        }

        /** Deletes a connection. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String connection) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/connections/{connection}", null), new String[] {landscape, connection}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a connection. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String connection, ConnectionsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/connections/{connection}", null), new String[] {landscape, connection}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a connection. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String connection, ConnectionsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/connections/{connection}", null), new String[] {landscape, connection}, query, null, options, Void.class);
        }

        /** Gives a connection. Needs a key that can read. */
        public Answer<Connection> get(String landscape, String connection) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections/{connection}", null), new String[] {landscape, connection}, null, null, Options.NONE, Connection.class);
        }

        /** Gives a connection. Needs a key that can read. */
        public Answer<Connection> get(String landscape, String connection, ConnectionsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections/{connection}", null), new String[] {landscape, connection}, query, null, Options.NONE, Connection.class);
        }

        /** Gives a connection. Needs a key that can read. */
        public Answer<Connection> get(String landscape, String connection, ConnectionsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections/{connection}", null), new String[] {landscape, connection}, query, null, options, Connection.class);
        }

        /** Lists connections by name. Needs a key that can read. */
        public Answer<ConnectionPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections", null), new String[] {landscape}, null, null, Options.NONE, ConnectionPage.class);
        }

        /** Lists connections by name. Needs a key that can read. */
        public Answer<ConnectionPage> list(String landscape, ConnectionsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections", null), new String[] {landscape}, query, null, Options.NONE, ConnectionPage.class);
        }

        /** Lists connections by name. Needs a key that can read. */
        public Answer<ConnectionPage> list(String landscape, ConnectionsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/connections", null), new String[] {landscape}, query, null, options, ConnectionPage.class);
        }

        /** Lists connections by name. Needs a key that can read. */
        public Iterable<Connection> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/connections", null), new String[] {landscape}, null, Options.NONE, Connection.class);
        }

        /** Lists connections by name. Needs a key that can read. */
        public Iterable<Connection> all(String landscape, ConnectionsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/connections", null), new String[] {landscape}, query, Options.NONE, Connection.class);
        }

        /** Has an AI suggest a description. The model stays as it is. Needs a key that can write. */
        public Answer<SuggestedDescription> suggest(String landscape, String connection, SuggestDescription body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/connections/{connection}/suggest-description", "application/json"), new String[] {landscape, connection}, null, body, Options.NONE, SuggestedDescription.class);
        }

        /** Has an AI suggest a description. The model stays as it is. Needs a key that can write. */
        public Answer<SuggestedDescription> suggest(String landscape, String connection, SuggestDescription body, ConnectionsSuggestQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/connections/{connection}/suggest-description", "application/json"), new String[] {landscape, connection}, query, body, Options.NONE, SuggestedDescription.class);
        }

        /** Has an AI suggest a description. The model stays as it is. Needs a key that can write. */
        public Answer<SuggestedDescription> suggest(String landscape, String connection, SuggestDescription body, ConnectionsSuggestQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/connections/{connection}/suggest-description", "application/json"), new String[] {landscape, connection}, query, body, options, SuggestedDescription.class);
        }

        /** Changes some fields of a connection, or what it connects. Needs a key that can write. */
        public Answer<Connection> update(String landscape, String connection, ConnectionFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/connections/{connection}", "application/json"), new String[] {landscape, connection}, null, body, Options.NONE, Connection.class);
        }

        /** Changes some fields of a connection, or what it connects. Needs a key that can write. */
        public Answer<Connection> update(String landscape, String connection, ConnectionFields body, ConnectionsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/connections/{connection}", "application/json"), new String[] {landscape, connection}, query, body, Options.NONE, Connection.class);
        }

        /** Changes some fields of a connection, or what it connects. Needs a key that can write. */
        public Answer<Connection> update(String landscape, String connection, ConnectionFields body, ConnectionsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/connections/{connection}", "application/json"), new String[] {landscape, connection}, query, body, options, Connection.class);
        }
    }

    public final class DecisionsApi {

        /** Adds a decision, as a draft. Needs a key that can write. */
        public Answer<Decision> create(String landscape, NewDecision body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/decisions", "application/json"), new String[] {landscape}, null, body, Options.NONE, Decision.class);
        }

        /** Adds a decision, as a draft. Needs a key that can write. */
        public Answer<Decision> create(String landscape, NewDecision body, DecisionsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/decisions", "application/json"), new String[] {landscape}, query, body, Options.NONE, Decision.class);
        }

        /** Adds a decision, as a draft. Needs a key that can write. */
        public Answer<Decision> create(String landscape, NewDecision body, DecisionsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/decisions", "application/json"), new String[] {landscape}, query, body, options, Decision.class);
        }

        /** Deletes a decision that wasn't accepted. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String decision) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/decisions/{decision}", null), new String[] {landscape, decision}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a decision that wasn't accepted. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String decision, DecisionsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/decisions/{decision}", null), new String[] {landscape, decision}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a decision that wasn't accepted. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String decision, DecisionsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/decisions/{decision}", null), new String[] {landscape, decision}, query, null, options, Void.class);
        }

        /** Gives a decision. Needs a key that can read. */
        public Answer<Decision> get(String landscape, String decision) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/decisions/{decision}", null), new String[] {landscape, decision}, null, null, Options.NONE, Decision.class);
        }

        /** Gives a decision. Needs a key that can read. */
        public Answer<Decision> get(String landscape, String decision, DecisionsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/decisions/{decision}", null), new String[] {landscape, decision}, query, null, Options.NONE, Decision.class);
        }

        /** Gives a decision. Needs a key that can read. */
        public Answer<Decision> get(String landscape, String decision, DecisionsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/decisions/{decision}", null), new String[] {landscape, decision}, query, null, options, Decision.class);
        }

        /** Lists decisions by number. Needs a key that can read. */
        public Answer<DecisionPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/decisions", null), new String[] {landscape}, null, null, Options.NONE, DecisionPage.class);
        }

        /** Lists decisions by number. Needs a key that can read. */
        public Answer<DecisionPage> list(String landscape, DecisionsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/decisions", null), new String[] {landscape}, query, null, Options.NONE, DecisionPage.class);
        }

        /** Lists decisions by number. Needs a key that can read. */
        public Answer<DecisionPage> list(String landscape, DecisionsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/decisions", null), new String[] {landscape}, query, null, options, DecisionPage.class);
        }

        /** Lists decisions by number. Needs a key that can read. */
        public Iterable<Decision> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/decisions", null), new String[] {landscape}, null, Options.NONE, Decision.class);
        }

        /** Lists decisions by number. Needs a key that can read. */
        public Iterable<Decision> all(String landscape, DecisionsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/decisions", null), new String[] {landscape}, query, Options.NONE, Decision.class);
        }

        /** Changes some fields of a decision, or accepts, rejects or supersedes it. Needs a key that can write. */
        public Answer<Decision> update(String landscape, String decision, DecisionFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/decisions/{decision}", "application/json"), new String[] {landscape, decision}, null, body, Options.NONE, Decision.class);
        }

        /** Changes some fields of a decision, or accepts, rejects or supersedes it. Needs a key that can write. */
        public Answer<Decision> update(String landscape, String decision, DecisionFields body, DecisionsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/decisions/{decision}", "application/json"), new String[] {landscape, decision}, query, body, Options.NONE, Decision.class);
        }

        /** Changes some fields of a decision, or accepts, rejects or supersedes it. Needs a key that can write. */
        public Answer<Decision> update(String landscape, String decision, DecisionFields body, DecisionsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/decisions/{decision}", "application/json"), new String[] {landscape, decision}, query, body, options, Decision.class);
        }
    }

    public final class DomainsApi {

        /** Adds a domain. Needs a key that can write. */
        public Answer<Domain> create(String landscape, NewDomain body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/domains", "application/json"), new String[] {landscape}, null, body, Options.NONE, Domain.class);
        }

        /** Adds a domain. Needs a key that can write. */
        public Answer<Domain> create(String landscape, NewDomain body, DomainsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/domains", "application/json"), new String[] {landscape}, query, body, Options.NONE, Domain.class);
        }

        /** Adds a domain. Needs a key that can write. */
        public Answer<Domain> create(String landscape, NewDomain body, DomainsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/domains", "application/json"), new String[] {landscape}, query, body, options, Domain.class);
        }

        /** Deletes a domain with all that's in it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String domain) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a domain with all that's in it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String domain, DomainsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a domain with all that's in it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String domain, DomainsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, query, null, options, Void.class);
        }

        /** Whether there's a domain. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String domain) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}/exists", null), new String[] {landscape, domain}, null, null, Options.NONE, Exists.class);
        }

        /** Whether there's a domain. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String domain, DomainsExistsQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}/exists", null), new String[] {landscape, domain}, query, null, Options.NONE, Exists.class);
        }

        /** Whether there's a domain. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String domain, DomainsExistsQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}/exists", null), new String[] {landscape, domain}, query, null, options, Exists.class);
        }

        /** Gives a domain. Needs a key that can read. */
        public Answer<Domain> get(String landscape, String domain) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, null, null, Options.NONE, Domain.class);
        }

        /** Gives a domain. Needs a key that can read. */
        public Answer<Domain> get(String landscape, String domain, DomainsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, query, null, Options.NONE, Domain.class);
        }

        /** Gives a domain. Needs a key that can read. */
        public Answer<Domain> get(String landscape, String domain, DomainsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, query, null, options, Domain.class);
        }

        /** Lists the domains by name. Needs a key that can read. */
        public Answer<DomainPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains", null), new String[] {landscape}, null, null, Options.NONE, DomainPage.class);
        }

        /** Lists the domains by name. Needs a key that can read. */
        public Answer<DomainPage> list(String landscape, DomainsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains", null), new String[] {landscape}, query, null, Options.NONE, DomainPage.class);
        }

        /** Lists the domains by name. Needs a key that can read. */
        public Answer<DomainPage> list(String landscape, DomainsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains", null), new String[] {landscape}, query, null, options, DomainPage.class);
        }

        /** Lists the domains by name. Needs a key that can read. */
        public Iterable<Domain> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/domains", null), new String[] {landscape}, null, Options.NONE, Domain.class);
        }

        /** Lists the domains by name. Needs a key that can read. */
        public Iterable<Domain> all(String landscape, DomainsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/domains", null), new String[] {landscape}, query, Options.NONE, Domain.class);
        }

        /** Changes some fields of a domain. Needs a key that can write. */
        public Answer<Domain> update(String landscape, String domain, DomainFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/domains/{domain}", "application/json"), new String[] {landscape, domain}, null, body, Options.NONE, Domain.class);
        }

        /** Changes some fields of a domain. Needs a key that can write. */
        public Answer<Domain> update(String landscape, String domain, DomainFields body, DomainsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/domains/{domain}", "application/json"), new String[] {landscape, domain}, query, body, Options.NONE, Domain.class);
        }

        /** Changes some fields of a domain. Needs a key that can write. */
        public Answer<Domain> update(String landscape, String domain, DomainFields body, DomainsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/domains/{domain}", "application/json"), new String[] {landscape, domain}, query, body, options, Domain.class);
        }
    }

    public final class DraftsApi {

        /** Starts a proposal from how things are now. Needs a key that can write. */
        public Answer<DraftInfo> create(String landscape, NewDraft body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/drafts", "application/json"), new String[] {landscape}, null, body, Options.NONE, DraftInfo.class);
        }

        /** Starts a proposal from how things are now. Needs a key that can write. */
        public Answer<DraftInfo> create(String landscape, NewDraft body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/drafts", "application/json"), new String[] {landscape}, null, body, options, DraftInfo.class);
        }

        /** Deletes a proposal. How things are now stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String draft) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/drafts/{draft}", null), new String[] {landscape, draft}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a proposal. How things are now stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String draft, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/drafts/{draft}", null), new String[] {landscape, draft}, null, null, options, Void.class);
        }

        /** Gives a proposal with what it changes, and what has to be decided to merge it. Needs a key that can read. */
        public Answer<DraftDetail> get(String landscape, String draft) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/drafts/{draft}", null), new String[] {landscape, draft}, null, null, Options.NONE, DraftDetail.class);
        }

        /** Gives a proposal with what it changes, and what has to be decided to merge it. Needs a key that can read. */
        public Answer<DraftDetail> get(String landscape, String draft, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/drafts/{draft}", null), new String[] {landscape, draft}, null, null, options, DraftDetail.class);
        }

        /** Lists proposals, the latest first. Needs a key that can read. */
        public Answer<DraftInfoPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/drafts", null), new String[] {landscape}, null, null, Options.NONE, DraftInfoPage.class);
        }

        /** Lists proposals, the latest first. Needs a key that can read. */
        public Answer<DraftInfoPage> list(String landscape, DraftsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/drafts", null), new String[] {landscape}, query, null, Options.NONE, DraftInfoPage.class);
        }

        /** Lists proposals, the latest first. Needs a key that can read. */
        public Answer<DraftInfoPage> list(String landscape, DraftsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/drafts", null), new String[] {landscape}, query, null, options, DraftInfoPage.class);
        }

        /** Lists proposals, the latest first. Needs a key that can read. */
        public Iterable<DraftInfo> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/drafts", null), new String[] {landscape}, null, Options.NONE, DraftInfo.class);
        }

        /** Lists proposals, the latest first. Needs a key that can read. */
        public Iterable<DraftInfo> all(String landscape, DraftsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/drafts", null), new String[] {landscape}, query, Options.NONE, DraftInfo.class);
        }

        /** Merges a proposal into how things are now, once, and keeps a version of that. Needs a key that can write. */
        public Answer<MergedDraft> merge(String landscape, String draft, DraftMerge body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/drafts/{draft}/merge", "application/json"), new String[] {landscape, draft}, null, body, Options.NONE, MergedDraft.class);
        }

        /** Merges a proposal into how things are now, once, and keeps a version of that. Needs a key that can write. */
        public Answer<MergedDraft> merge(String landscape, String draft, DraftMerge body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/drafts/{draft}/merge", "application/json"), new String[] {landscape, draft}, null, body, options, MergedDraft.class);
        }

        /** Changes what a proposal is called, or puts it aside. Needs a key that can write. */
        public Answer<DraftInfo> update(String landscape, String draft, DraftFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/drafts/{draft}", "application/json"), new String[] {landscape, draft}, null, body, Options.NONE, DraftInfo.class);
        }

        /** Changes what a proposal is called, or puts it aside. Needs a key that can write. */
        public Answer<DraftInfo> update(String landscape, String draft, DraftFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/drafts/{draft}", "application/json"), new String[] {landscape, draft}, null, body, options, DraftInfo.class);
        }
    }

    public final class LandscapeTechnologiesApi {

        /** Adds a technology that only this landscape has. Needs a key that can write. */
        public Answer<Technology> create(String landscape, NewLandscapeTechnology body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/technologies", "application/json"), new String[] {landscape}, null, body, Options.NONE, Technology.class);
        }

        /** Adds a technology that only this landscape has. Needs a key that can write. */
        public Answer<Technology> create(String landscape, NewLandscapeTechnology body, LandscapeTechnologiesCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/technologies", "application/json"), new String[] {landscape}, query, body, Options.NONE, Technology.class);
        }

        /** Adds a technology that only this landscape has. Needs a key that can write. */
        public Answer<Technology> create(String landscape, NewLandscapeTechnology body, LandscapeTechnologiesCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/technologies", "application/json"), new String[] {landscape}, query, body, options, Technology.class);
        }

        /** Takes a technology out of a landscape, and off all that has it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String technology) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/technologies/{technology}", null), new String[] {landscape, technology}, null, null, Options.NONE, Void.class);
        }

        /** Takes a technology out of a landscape, and off all that has it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String technology, LandscapeTechnologiesDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/technologies/{technology}", null), new String[] {landscape, technology}, query, null, Options.NONE, Void.class);
        }

        /** Takes a technology out of a landscape, and off all that has it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String technology, LandscapeTechnologiesDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/technologies/{technology}", null), new String[] {landscape, technology}, query, null, options, Void.class);
        }

        /** Gives a technology that a landscape knows. Needs a key that can read. */
        public Answer<Technology> get(String landscape, String technology) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/technologies/{technology}", null), new String[] {landscape, technology}, null, null, Options.NONE, Technology.class);
        }

        /** Gives a technology that a landscape knows. Needs a key that can read. */
        public Answer<Technology> get(String landscape, String technology, LandscapeTechnologiesGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/technologies/{technology}", null), new String[] {landscape, technology}, query, null, Options.NONE, Technology.class);
        }

        /** Gives a technology that a landscape knows. Needs a key that can read. */
        public Answer<Technology> get(String landscape, String technology, LandscapeTechnologiesGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/technologies/{technology}", null), new String[] {landscape, technology}, query, null, options, Technology.class);
        }

        /** Lists the technologies that a landscape knows, by name. Needs a key that can read. */
        public Answer<TechnologyPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/technologies", null), new String[] {landscape}, null, null, Options.NONE, TechnologyPage.class);
        }

        /** Lists the technologies that a landscape knows, by name. Needs a key that can read. */
        public Answer<TechnologyPage> list(String landscape, LandscapeTechnologiesListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/technologies", null), new String[] {landscape}, query, null, Options.NONE, TechnologyPage.class);
        }

        /** Lists the technologies that a landscape knows, by name. Needs a key that can read. */
        public Answer<TechnologyPage> list(String landscape, LandscapeTechnologiesListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/technologies", null), new String[] {landscape}, query, null, options, TechnologyPage.class);
        }

        /** Lists the technologies that a landscape knows, by name. Needs a key that can read. */
        public Iterable<Technology> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/technologies", null), new String[] {landscape}, null, Options.NONE, Technology.class);
        }

        /** Lists the technologies that a landscape knows, by name. Needs a key that can read. */
        public Iterable<Technology> all(String landscape, LandscapeTechnologiesListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/technologies", null), new String[] {landscape}, query, Options.NONE, Technology.class);
        }

        /** Changes some fields of a technology in a landscape. Needs a key that can write. */
        public Answer<Technology> update(String landscape, String technology, LandscapeTechnologyFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/technologies/{technology}", "application/json"), new String[] {landscape, technology}, null, body, Options.NONE, Technology.class);
        }

        /** Changes some fields of a technology in a landscape. Needs a key that can write. */
        public Answer<Technology> update(String landscape, String technology, LandscapeTechnologyFields body, LandscapeTechnologiesUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/technologies/{technology}", "application/json"), new String[] {landscape, technology}, query, body, Options.NONE, Technology.class);
        }

        /** Changes some fields of a technology in a landscape. Needs a key that can write. */
        public Answer<Technology> update(String landscape, String technology, LandscapeTechnologyFields body, LandscapeTechnologiesUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/technologies/{technology}", "application/json"), new String[] {landscape, technology}, query, body, options, Technology.class);
        }
    }

    public final class ObjectsApi {

        /** Adds an object to the model. Needs a key that can write. */
        public Answer<ModelObject> create(String landscape, NewObject body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/objects", "application/json"), new String[] {landscape}, null, body, Options.NONE, ModelObject.class);
        }

        /** Adds an object to the model. Needs a key that can write. */
        public Answer<ModelObject> create(String landscape, NewObject body, ObjectsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/objects", "application/json"), new String[] {landscape}, query, body, Options.NONE, ModelObject.class);
        }

        /** Adds an object to the model. Needs a key that can write. */
        public Answer<ModelObject> create(String landscape, NewObject body, ObjectsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/objects", "application/json"), new String[] {landscape}, query, body, options, ModelObject.class);
        }

        /** Gives a table with a row for each object. Needs a key that can read. */
        public Answer<byte[]> csv(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects.csv", null), new String[] {landscape}, null, null, Options.NONE, byte[].class);
        }

        /** Gives a table with a row for each object. Needs a key that can read. */
        public Answer<byte[]> csv(String landscape, ObjectsCsvQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects.csv", null), new String[] {landscape}, query, null, Options.NONE, byte[].class);
        }

        /** Gives a table with a row for each object. Needs a key that can read. */
        public Answer<byte[]> csv(String landscape, ObjectsCsvQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects.csv", null), new String[] {landscape}, query, null, options, byte[].class);
        }

        /** Deletes an object with all that's in it, and its connections. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String object) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, null, null, Options.NONE, Void.class);
        }

        /** Deletes an object with all that's in it, and its connections. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String object, ObjectsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, query, null, Options.NONE, Void.class);
        }

        /** Deletes an object with all that's in it, and its connections. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String object, ObjectsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, query, null, options, Void.class);
        }

        /** Lists what an object needs and what needs it. Needs a key that can read. */
        public Answer<DependencyPage> dependencies(String landscape, String object) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects/{object}/dependencies", null), new String[] {landscape, object}, null, null, Options.NONE, DependencyPage.class);
        }

        /** Lists what an object needs and what needs it. Needs a key that can read. */
        public Answer<DependencyPage> dependencies(String landscape, String object, ObjectsDependenciesQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects/{object}/dependencies", null), new String[] {landscape, object}, query, null, Options.NONE, DependencyPage.class);
        }

        /** Lists what an object needs and what needs it. Needs a key that can read. */
        public Answer<DependencyPage> dependencies(String landscape, String object, ObjectsDependenciesQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects/{object}/dependencies", null), new String[] {landscape, object}, query, null, options, DependencyPage.class);
        }

        /** Lists what an object needs and what needs it. Needs a key that can read. */
        public Iterable<Dependency> dependenciesAll(String landscape, String object) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/objects/{object}/dependencies", null), new String[] {landscape, object}, null, Options.NONE, Dependency.class);
        }

        /** Lists what an object needs and what needs it. Needs a key that can read. */
        public Iterable<Dependency> dependenciesAll(String landscape, String object, ObjectsDependenciesQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/objects/{object}/dependencies", null), new String[] {landscape, object}, query, Options.NONE, Dependency.class);
        }

        /** Gives what each object needs and what needs it, all at once. Needs a key that can read. */
        public Answer<byte[]> dependenciesJson(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/dependencies.json", null), new String[] {landscape}, null, null, Options.NONE, byte[].class);
        }

        /** Gives what each object needs and what needs it, all at once. Needs a key that can read. */
        public Answer<byte[]> dependenciesJson(String landscape, ObjectsDependenciesJsonQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/dependencies.json", null), new String[] {landscape}, query, null, Options.NONE, byte[].class);
        }

        /** Gives what each object needs and what needs it, all at once. Needs a key that can read. */
        public Answer<byte[]> dependenciesJson(String landscape, ObjectsDependenciesJsonQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/dependencies.json", null), new String[] {landscape}, query, null, options, byte[].class);
        }

        /** Gives an object. Needs a key that can read. */
        public Answer<ModelObject> get(String landscape, String object) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, null, null, Options.NONE, ModelObject.class);
        }

        /** Gives an object. Needs a key that can read. */
        public Answer<ModelObject> get(String landscape, String object, ObjectsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, query, null, Options.NONE, ModelObject.class);
        }

        /** Gives an object. Needs a key that can read. */
        public Answer<ModelObject> get(String landscape, String object, ObjectsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, query, null, options, ModelObject.class);
        }

        /** Lists objects by name. Needs a key that can read. */
        public Answer<ObjectPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects", null), new String[] {landscape}, null, null, Options.NONE, ObjectPage.class);
        }

        /** Lists objects by name. Needs a key that can read. */
        public Answer<ObjectPage> list(String landscape, ObjectsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects", null), new String[] {landscape}, query, null, Options.NONE, ObjectPage.class);
        }

        /** Lists objects by name. Needs a key that can read. */
        public Answer<ObjectPage> list(String landscape, ObjectsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects", null), new String[] {landscape}, query, null, options, ObjectPage.class);
        }

        /** Lists objects by name. Needs a key that can read. */
        public Iterable<ModelObject> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/objects", null), new String[] {landscape}, null, Options.NONE, ModelObject.class);
        }

        /** Lists objects by name. Needs a key that can read. */
        public Iterable<ModelObject> all(String landscape, ObjectsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/objects", null), new String[] {landscape}, query, Options.NONE, ModelObject.class);
        }

        /** Changes some fields of an object, moves it, or makes it another kind. Needs a key that can write. */
        public Answer<ModelObject> update(String landscape, String object, ObjectFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/objects/{object}", "application/json"), new String[] {landscape, object}, null, body, Options.NONE, ModelObject.class);
        }

        /** Changes some fields of an object, moves it, or makes it another kind. Needs a key that can write. */
        public Answer<ModelObject> update(String landscape, String object, ObjectFields body, ObjectsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/objects/{object}", "application/json"), new String[] {landscape, object}, query, body, Options.NONE, ModelObject.class);
        }

        /** Changes some fields of an object, moves it, or makes it another kind. Needs a key that can write. */
        public Answer<ModelObject> update(String landscape, String object, ObjectFields body, ObjectsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/objects/{object}", "application/json"), new String[] {landscape, object}, query, body, options, ModelObject.class);
        }
    }

    public final class RevertsApi {

        /** Goes back to a version with all of the landscape. How it is now is kept as a version first. Needs a key that can look after the organization. */
        public Answer<Revert> create(String landscape, NewRevert body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/reverts", "application/json"), new String[] {landscape}, null, body, Options.NONE, Revert.class);
        }

        /** Goes back to a version with all of the landscape. How it is now is kept as a version first. Needs a key that can look after the organization. */
        public Answer<Revert> create(String landscape, NewRevert body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/reverts", "application/json"), new String[] {landscape}, null, body, options, Revert.class);
        }

        /** Gives when somebody went back to a version, and why. Needs a key that can read. */
        public Answer<Revert> get(String landscape, String revert) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/reverts/{revert}", null), new String[] {landscape, revert}, null, null, Options.NONE, Revert.class);
        }

        /** Gives when somebody went back to a version, and why. Needs a key that can read. */
        public Answer<Revert> get(String landscape, String revert, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/reverts/{revert}", null), new String[] {landscape, revert}, null, null, options, Revert.class);
        }

        /** Lists when somebody went back to a version, and why. The latest is first. Needs a key that can read. */
        public Answer<RevertPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/reverts", null), new String[] {landscape}, null, null, Options.NONE, RevertPage.class);
        }

        /** Lists when somebody went back to a version, and why. The latest is first. Needs a key that can read. */
        public Answer<RevertPage> list(String landscape, RevertsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/reverts", null), new String[] {landscape}, query, null, Options.NONE, RevertPage.class);
        }

        /** Lists when somebody went back to a version, and why. The latest is first. Needs a key that can read. */
        public Answer<RevertPage> list(String landscape, RevertsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/reverts", null), new String[] {landscape}, query, null, options, RevertPage.class);
        }

        /** Lists when somebody went back to a version, and why. The latest is first. Needs a key that can read. */
        public Iterable<Revert> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/reverts", null), new String[] {landscape}, null, Options.NONE, Revert.class);
        }

        /** Lists when somebody went back to a version, and why. The latest is first. Needs a key that can read. */
        public Iterable<Revert> all(String landscape, RevertsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/reverts", null), new String[] {landscape}, query, Options.NONE, Revert.class);
        }
    }

    public final class TagGroupsApi {

        /** Adds a group of tags. Needs a key that can write. */
        public Answer<TagGroup> create(String landscape, NewTagGroup body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/tag-groups", "application/json"), new String[] {landscape}, null, body, Options.NONE, TagGroup.class);
        }

        /** Adds a group of tags. Needs a key that can write. */
        public Answer<TagGroup> create(String landscape, NewTagGroup body, TagGroupsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/tag-groups", "application/json"), new String[] {landscape}, query, body, Options.NONE, TagGroup.class);
        }

        /** Adds a group of tags. Needs a key that can write. */
        public Answer<TagGroup> create(String landscape, NewTagGroup body, TagGroupsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/tag-groups", "application/json"), new String[] {landscape}, query, body, options, TagGroup.class);
        }

        /** Deletes a group with its tags. What had them stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String group) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/tag-groups/{group}", null), new String[] {landscape, group}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a group with its tags. What had them stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String group, TagGroupsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/tag-groups/{group}", null), new String[] {landscape, group}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a group with its tags. What had them stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String group, TagGroupsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/tag-groups/{group}", null), new String[] {landscape, group}, query, null, options, Void.class);
        }

        /** Gives a group of tags. Needs a key that can read. */
        public Answer<TagGroup> get(String landscape, String group) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tag-groups/{group}", null), new String[] {landscape, group}, null, null, Options.NONE, TagGroup.class);
        }

        /** Gives a group of tags. Needs a key that can read. */
        public Answer<TagGroup> get(String landscape, String group, TagGroupsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tag-groups/{group}", null), new String[] {landscape, group}, query, null, Options.NONE, TagGroup.class);
        }

        /** Gives a group of tags. Needs a key that can read. */
        public Answer<TagGroup> get(String landscape, String group, TagGroupsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tag-groups/{group}", null), new String[] {landscape, group}, query, null, options, TagGroup.class);
        }

        /** Lists the groups of tags by name. Needs a key that can read. */
        public Answer<TagGroupPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tag-groups", null), new String[] {landscape}, null, null, Options.NONE, TagGroupPage.class);
        }

        /** Lists the groups of tags by name. Needs a key that can read. */
        public Answer<TagGroupPage> list(String landscape, TagGroupsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tag-groups", null), new String[] {landscape}, query, null, Options.NONE, TagGroupPage.class);
        }

        /** Lists the groups of tags by name. Needs a key that can read. */
        public Answer<TagGroupPage> list(String landscape, TagGroupsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tag-groups", null), new String[] {landscape}, query, null, options, TagGroupPage.class);
        }

        /** Lists the groups of tags by name. Needs a key that can read. */
        public Iterable<TagGroup> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/tag-groups", null), new String[] {landscape}, null, Options.NONE, TagGroup.class);
        }

        /** Lists the groups of tags by name. Needs a key that can read. */
        public Iterable<TagGroup> all(String landscape, TagGroupsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/tag-groups", null), new String[] {landscape}, query, Options.NONE, TagGroup.class);
        }

        /** Changes some fields of a group of tags. Needs a key that can write. */
        public Answer<TagGroup> update(String landscape, String group, TagGroupFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/tag-groups/{group}", "application/json"), new String[] {landscape, group}, null, body, Options.NONE, TagGroup.class);
        }

        /** Changes some fields of a group of tags. Needs a key that can write. */
        public Answer<TagGroup> update(String landscape, String group, TagGroupFields body, TagGroupsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/tag-groups/{group}", "application/json"), new String[] {landscape, group}, query, body, Options.NONE, TagGroup.class);
        }

        /** Changes some fields of a group of tags. Needs a key that can write. */
        public Answer<TagGroup> update(String landscape, String group, TagGroupFields body, TagGroupsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/tag-groups/{group}", "application/json"), new String[] {landscape, group}, query, body, options, TagGroup.class);
        }
    }

    public final class TagsApi {

        /** Adds a tag to a group. Needs a key that can write. */
        public Answer<Tag> create(String landscape, NewTag body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/tags", "application/json"), new String[] {landscape}, null, body, Options.NONE, Tag.class);
        }

        /** Adds a tag to a group. Needs a key that can write. */
        public Answer<Tag> create(String landscape, NewTag body, TagsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/tags", "application/json"), new String[] {landscape}, query, body, Options.NONE, Tag.class);
        }

        /** Adds a tag to a group. Needs a key that can write. */
        public Answer<Tag> create(String landscape, NewTag body, TagsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/tags", "application/json"), new String[] {landscape}, query, body, options, Tag.class);
        }

        /** Deletes a tag. What had it stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String tag) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/tags/{tag}", null), new String[] {landscape, tag}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a tag. What had it stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String tag, TagsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/tags/{tag}", null), new String[] {landscape, tag}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a tag. What had it stays. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String tag, TagsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/tags/{tag}", null), new String[] {landscape, tag}, query, null, options, Void.class);
        }

        /** Gives a tag. Needs a key that can read. */
        public Answer<Tag> get(String landscape, String tag) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tags/{tag}", null), new String[] {landscape, tag}, null, null, Options.NONE, Tag.class);
        }

        /** Gives a tag. Needs a key that can read. */
        public Answer<Tag> get(String landscape, String tag, TagsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tags/{tag}", null), new String[] {landscape, tag}, query, null, Options.NONE, Tag.class);
        }

        /** Gives a tag. Needs a key that can read. */
        public Answer<Tag> get(String landscape, String tag, TagsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tags/{tag}", null), new String[] {landscape, tag}, query, null, options, Tag.class);
        }

        /** Lists tags by name. Needs a key that can read. */
        public Answer<TagPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tags", null), new String[] {landscape}, null, null, Options.NONE, TagPage.class);
        }

        /** Lists tags by name. Needs a key that can read. */
        public Answer<TagPage> list(String landscape, TagsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tags", null), new String[] {landscape}, query, null, Options.NONE, TagPage.class);
        }

        /** Lists tags by name. Needs a key that can read. */
        public Answer<TagPage> list(String landscape, TagsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/tags", null), new String[] {landscape}, query, null, options, TagPage.class);
        }

        /** Lists tags by name. Needs a key that can read. */
        public Iterable<Tag> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/tags", null), new String[] {landscape}, null, Options.NONE, Tag.class);
        }

        /** Lists tags by name. Needs a key that can read. */
        public Iterable<Tag> all(String landscape, TagsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/tags", null), new String[] {landscape}, query, Options.NONE, Tag.class);
        }

        /** Changes some fields of a tag, or puts it into another group. Needs a key that can write. */
        public Answer<Tag> update(String landscape, String tag, TagFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/tags/{tag}", "application/json"), new String[] {landscape, tag}, null, body, Options.NONE, Tag.class);
        }

        /** Changes some fields of a tag, or puts it into another group. Needs a key that can write. */
        public Answer<Tag> update(String landscape, String tag, TagFields body, TagsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/tags/{tag}", "application/json"), new String[] {landscape, tag}, query, body, Options.NONE, Tag.class);
        }

        /** Changes some fields of a tag, or puts it into another group. Needs a key that can write. */
        public Answer<Tag> update(String landscape, String tag, TagFields body, TagsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/tags/{tag}", "application/json"), new String[] {landscape, tag}, query, body, options, Tag.class);
        }
    }

    public final class TeamsApi {

        /** Puts somebody into a team. Needs a key that can look after the organization. */
        public Answer<TeamInfo> addMember(String organization, String team, String user) {
            return Api.this.one(new Operation("PUT", "/organizations/{organization}/teams/{team}/members/{user}", null), new String[] {organization, team, user}, null, null, Options.NONE, TeamInfo.class);
        }

        /** Puts somebody into a team. Needs a key that can look after the organization. */
        public Answer<TeamInfo> addMember(String organization, String team, String user, Options options) {
            return Api.this.one(new Operation("PUT", "/organizations/{organization}/teams/{team}/members/{user}", null), new String[] {organization, team, user}, null, null, options, TeamInfo.class);
        }

        /** Adds a team. Needs a key that can look after the organization. */
        public Answer<TeamInfo> create(String organization, TeamFields body) {
            return Api.this.one(new Operation("POST", "/organizations/{organization}/teams", "application/json"), new String[] {organization}, null, body, Options.NONE, TeamInfo.class);
        }

        /** Adds a team. Needs a key that can look after the organization. */
        public Answer<TeamInfo> create(String organization, TeamFields body, Options options) {
            return Api.this.one(new Operation("POST", "/organizations/{organization}/teams", "application/json"), new String[] {organization}, null, body, options, TeamInfo.class);
        }

        /** Deletes a team. What it owns can go to another one. Needs a key that can look after the organization. */
        public Answer<Void> delete(String organization, String team) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/teams/{team}", null), new String[] {organization, team}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a team. What it owns can go to another one. Needs a key that can look after the organization. */
        public Answer<Void> delete(String organization, String team, TeamsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/teams/{team}", null), new String[] {organization, team}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a team. What it owns can go to another one. Needs a key that can look after the organization. */
        public Answer<Void> delete(String organization, String team, TeamsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/teams/{team}", null), new String[] {organization, team}, query, null, options, Void.class);
        }

        /** Gives a team, with who's in it. Needs a key that can read. */
        public Answer<TeamInfo> get(String organization, String team) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams/{team}", null), new String[] {organization, team}, null, null, Options.NONE, TeamInfo.class);
        }

        /** Gives a team, with who's in it. Needs a key that can read. */
        public Answer<TeamInfo> get(String organization, String team, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams/{team}", null), new String[] {organization, team}, null, null, options, TeamInfo.class);
        }

        /** Lists the landscapes where a team owns something, by name. Only those that the key is for. Needs a key that can read. */
        public Answer<OwnedLandscapePage> landscapes(String organization, String team) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams/{team}/landscapes", null), new String[] {organization, team}, null, null, Options.NONE, OwnedLandscapePage.class);
        }

        /** Lists the landscapes where a team owns something, by name. Only those that the key is for. Needs a key that can read. */
        public Answer<OwnedLandscapePage> landscapes(String organization, String team, TeamsLandscapesQuery query) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams/{team}/landscapes", null), new String[] {organization, team}, query, null, Options.NONE, OwnedLandscapePage.class);
        }

        /** Lists the landscapes where a team owns something, by name. Only those that the key is for. Needs a key that can read. */
        public Answer<OwnedLandscapePage> landscapes(String organization, String team, TeamsLandscapesQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams/{team}/landscapes", null), new String[] {organization, team}, query, null, options, OwnedLandscapePage.class);
        }

        /** Lists the landscapes where a team owns something, by name. Only those that the key is for. Needs a key that can read. */
        public Iterable<OwnedLandscape> landscapesAll(String organization, String team) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/teams/{team}/landscapes", null), new String[] {organization, team}, null, Options.NONE, OwnedLandscape.class);
        }

        /** Lists the landscapes where a team owns something, by name. Only those that the key is for. Needs a key that can read. */
        public Iterable<OwnedLandscape> landscapesAll(String organization, String team, TeamsLandscapesQuery query) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/teams/{team}/landscapes", null), new String[] {organization, team}, query, Options.NONE, OwnedLandscape.class);
        }

        /** Lists the teams by name, with who's in them. Needs a key that can read. */
        public Answer<TeamInfoPage> list(String organization) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams", null), new String[] {organization}, null, null, Options.NONE, TeamInfoPage.class);
        }

        /** Lists the teams by name, with who's in them. Needs a key that can read. */
        public Answer<TeamInfoPage> list(String organization, TeamsListQuery query) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams", null), new String[] {organization}, query, null, Options.NONE, TeamInfoPage.class);
        }

        /** Lists the teams by name, with who's in them. Needs a key that can read. */
        public Answer<TeamInfoPage> list(String organization, TeamsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams", null), new String[] {organization}, query, null, options, TeamInfoPage.class);
        }

        /** Lists the teams by name, with who's in them. Needs a key that can read. */
        public Iterable<TeamInfo> all(String organization) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/teams", null), new String[] {organization}, null, Options.NONE, TeamInfo.class);
        }

        /** Lists the teams by name, with who's in them. Needs a key that can read. */
        public Iterable<TeamInfo> all(String organization, TeamsListQuery query) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/teams", null), new String[] {organization}, query, Options.NONE, TeamInfo.class);
        }

        /** Lists the objects that a team owns, by name. Only those in landscapes that the key is for. Needs a key that can read. */
        public Answer<OwnedObjectPage> objects(String organization, String team) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams/{team}/objects", null), new String[] {organization, team}, null, null, Options.NONE, OwnedObjectPage.class);
        }

        /** Lists the objects that a team owns, by name. Only those in landscapes that the key is for. Needs a key that can read. */
        public Answer<OwnedObjectPage> objects(String organization, String team, TeamsObjectsQuery query) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams/{team}/objects", null), new String[] {organization, team}, query, null, Options.NONE, OwnedObjectPage.class);
        }

        /** Lists the objects that a team owns, by name. Only those in landscapes that the key is for. Needs a key that can read. */
        public Answer<OwnedObjectPage> objects(String organization, String team, TeamsObjectsQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/teams/{team}/objects", null), new String[] {organization, team}, query, null, options, OwnedObjectPage.class);
        }

        /** Lists the objects that a team owns, by name. Only those in landscapes that the key is for. Needs a key that can read. */
        public Iterable<OwnedObject> objectsAll(String organization, String team) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/teams/{team}/objects", null), new String[] {organization, team}, null, Options.NONE, OwnedObject.class);
        }

        /** Lists the objects that a team owns, by name. Only those in landscapes that the key is for. Needs a key that can read. */
        public Iterable<OwnedObject> objectsAll(String organization, String team, TeamsObjectsQuery query) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/teams/{team}/objects", null), new String[] {organization, team}, query, Options.NONE, OwnedObject.class);
        }

        /** Takes somebody out of a team. Needs a key that can look after the organization. */
        public Answer<TeamInfo> removeMember(String organization, String team, String user) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/teams/{team}/members/{user}", null), new String[] {organization, team, user}, null, null, Options.NONE, TeamInfo.class);
        }

        /** Takes somebody out of a team. Needs a key that can look after the organization. */
        public Answer<TeamInfo> removeMember(String organization, String team, String user, Options options) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/teams/{team}/members/{user}", null), new String[] {organization, team, user}, null, null, options, TeamInfo.class);
        }

        /** Changes some fields of a team, in all landscapes that know it. Needs a key that can look after the organization. */
        public Answer<TeamInfo> update(String organization, String team, TeamFields body) {
            return Api.this.one(new Operation("PATCH", "/organizations/{organization}/teams/{team}", "application/json"), new String[] {organization, team}, null, body, Options.NONE, TeamInfo.class);
        }

        /** Changes some fields of a team, in all landscapes that know it. Needs a key that can look after the organization. */
        public Answer<TeamInfo> update(String organization, String team, TeamFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/organizations/{organization}/teams/{team}", "application/json"), new String[] {organization, team}, null, body, options, TeamInfo.class);
        }
    }

    public final class TechnologiesApi {

        /** Adds a technology that only the organization has. Needs a key that can look after the organization. */
        public Answer<OrganizationTechnology> create(String organization, NewOrganizationTechnology body) {
            return Api.this.one(new Operation("POST", "/organizations/{organization}/technologies", "application/json"), new String[] {organization}, null, body, Options.NONE, OrganizationTechnology.class);
        }

        /** Adds a technology that only the organization has. Needs a key that can look after the organization. */
        public Answer<OrganizationTechnology> create(String organization, NewOrganizationTechnology body, Options options) {
            return Api.this.one(new Operation("POST", "/organizations/{organization}/technologies", "application/json"), new String[] {organization}, null, body, options, OrganizationTechnology.class);
        }

        /** Takes a technology out of the list. Landscapes that have it keep it. Needs a key that can look after the organization. */
        public Answer<Void> delete(String organization, String technology) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/technologies/{technology}", null), new String[] {organization, technology}, null, null, Options.NONE, Void.class);
        }

        /** Takes a technology out of the list. Landscapes that have it keep it. Needs a key that can look after the organization. */
        public Answer<Void> delete(String organization, String technology, Options options) {
            return Api.this.one(new Operation("DELETE", "/organizations/{organization}/technologies/{technology}", null), new String[] {organization, technology}, null, null, options, Void.class);
        }

        /** Gives a technology of the organization. Needs a key that can read. */
        public Answer<OrganizationTechnology> get(String organization, String technology) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/technologies/{technology}", null), new String[] {organization, technology}, null, null, Options.NONE, OrganizationTechnology.class);
        }

        /** Gives a technology of the organization. Needs a key that can read. */
        public Answer<OrganizationTechnology> get(String organization, String technology, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/technologies/{technology}", null), new String[] {organization, technology}, null, null, options, OrganizationTechnology.class);
        }

        /** Lists the technologies that only the organization has, by name. Needs a key that can read. */
        public Answer<OrganizationTechnologyPage> list(String organization) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/technologies", null), new String[] {organization}, null, null, Options.NONE, OrganizationTechnologyPage.class);
        }

        /** Lists the technologies that only the organization has, by name. Needs a key that can read. */
        public Answer<OrganizationTechnologyPage> list(String organization, TechnologiesListQuery query) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/technologies", null), new String[] {organization}, query, null, Options.NONE, OrganizationTechnologyPage.class);
        }

        /** Lists the technologies that only the organization has, by name. Needs a key that can read. */
        public Answer<OrganizationTechnologyPage> list(String organization, TechnologiesListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/technologies", null), new String[] {organization}, query, null, options, OrganizationTechnologyPage.class);
        }

        /** Lists the technologies that only the organization has, by name. Needs a key that can read. */
        public Iterable<OrganizationTechnology> all(String organization) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/technologies", null), new String[] {organization}, null, Options.NONE, OrganizationTechnology.class);
        }

        /** Lists the technologies that only the organization has, by name. Needs a key that can read. */
        public Iterable<OrganizationTechnology> all(String organization, TechnologiesListQuery query) {
            return Api.this.all(new Operation("GET", "/organizations/{organization}/technologies", null), new String[] {organization}, query, Options.NONE, OrganizationTechnology.class);
        }

        /** Gives the picture of a technology of the organization. Needs a key that can read. */
        public Answer<byte[]> picture(String organization, String technology) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/technologies/{technology}/picture", null), new String[] {organization, technology}, null, null, Options.NONE, byte[].class);
        }

        /** Gives the picture of a technology of the organization. Needs a key that can read. */
        public Answer<byte[]> picture(String organization, String technology, Options options) {
            return Api.this.one(new Operation("GET", "/organizations/{organization}/technologies/{technology}/picture", null), new String[] {organization, technology}, null, null, options, byte[].class);
        }

        /** Gives a technology of the organization a picture, which is sent as it is. Needs a key that can look after the organization. */
        public Answer<OrganizationTechnology> setPicture(String organization, String technology, byte[] body) {
            return Api.this.one(new Operation("PUT", "/organizations/{organization}/technologies/{technology}/picture", "image/*"), new String[] {organization, technology}, null, body, Options.NONE, OrganizationTechnology.class);
        }

        /** Gives a technology of the organization a picture, which is sent as it is. Needs a key that can look after the organization. */
        public Answer<OrganizationTechnology> setPicture(String organization, String technology, byte[] body, Options options) {
            return Api.this.one(new Operation("PUT", "/organizations/{organization}/technologies/{technology}/picture", "image/*"), new String[] {organization, technology}, null, body, options, OrganizationTechnology.class);
        }

        /** Changes some fields of a technology. Landscapes that have it keep it as it was. Needs a key that can look after the organization. */
        public Answer<OrganizationTechnology> update(String organization, String technology, OrganizationTechnologyFields body) {
            return Api.this.one(new Operation("PATCH", "/organizations/{organization}/technologies/{technology}", "application/json"), new String[] {organization, technology}, null, body, Options.NONE, OrganizationTechnology.class);
        }

        /** Changes some fields of a technology. Landscapes that have it keep it as it was. Needs a key that can look after the organization. */
        public Answer<OrganizationTechnology> update(String organization, String technology, OrganizationTechnologyFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/organizations/{organization}/technologies/{technology}", "application/json"), new String[] {organization, technology}, null, body, options, OrganizationTechnology.class);
        }
    }

    public final class VersionsApi {

        /** Keeps a version of how things are now. Needs a key that can write. */
        public Answer<VersionInfo> create(String landscape, NewVersion body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/versions", "application/json"), new String[] {landscape}, null, body, Options.NONE, VersionInfo.class);
        }

        /** Keeps a version of how things are now. Needs a key that can write. */
        public Answer<VersionInfo> create(String landscape, NewVersion body, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/versions", "application/json"), new String[] {landscape}, null, body, options, VersionInfo.class);
        }

        /** Deletes a version for good. Links that show it end. Needs a key that can look after the organization. */
        public Answer<Void> delete(String landscape, String version) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/versions/{version}", null), new String[] {landscape, version}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a version for good. Links that show it end. Needs a key that can look after the organization. */
        public Answer<Void> delete(String landscape, String version, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/versions/{version}", null), new String[] {landscape, version}, null, null, options, Void.class);
        }

        /** Gives what's noted about a version. Needs a key that can read. */
        public Answer<VersionInfo> get(String landscape, String version) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/versions/{version}", null), new String[] {landscape, version}, null, null, Options.NONE, VersionInfo.class);
        }

        /** Gives what's noted about a version. Needs a key that can read. */
        public Answer<VersionInfo> get(String landscape, String version, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/versions/{version}", null), new String[] {landscape, version}, null, null, options, VersionInfo.class);
        }

        /** Lists versions, the latest first. Needs a key that can read. */
        public Answer<VersionInfoPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/versions", null), new String[] {landscape}, null, null, Options.NONE, VersionInfoPage.class);
        }

        /** Lists versions, the latest first. Needs a key that can read. */
        public Answer<VersionInfoPage> list(String landscape, VersionsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/versions", null), new String[] {landscape}, query, null, Options.NONE, VersionInfoPage.class);
        }

        /** Lists versions, the latest first. Needs a key that can read. */
        public Answer<VersionInfoPage> list(String landscape, VersionsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/versions", null), new String[] {landscape}, query, null, options, VersionInfoPage.class);
        }

        /** Lists versions, the latest first. Needs a key that can read. */
        public Iterable<VersionInfo> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/versions", null), new String[] {landscape}, null, Options.NONE, VersionInfo.class);
        }

        /** Lists versions, the latest first. Needs a key that can read. */
        public Iterable<VersionInfo> all(String landscape, VersionsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/versions", null), new String[] {landscape}, query, Options.NONE, VersionInfo.class);
        }

        /** Changes the name or the notes of a version. Needs a key that can write. */
        public Answer<VersionInfo> update(String landscape, String version, VersionFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/versions/{version}", "application/json"), new String[] {landscape, version}, null, body, Options.NONE, VersionInfo.class);
        }

        /** Changes the name or the notes of a version. Needs a key that can write. */
        public Answer<VersionInfo> update(String landscape, String version, VersionFields body, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/versions/{version}", "application/json"), new String[] {landscape, version}, null, body, options, VersionInfo.class);
        }
    }
}
