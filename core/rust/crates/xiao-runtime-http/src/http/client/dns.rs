//! c-ares 原生查询由调用线程驱动，取消后销毁 channel 再归还套接字。

#[cfg(test)]
use std::net::SocketAddr;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use c_ares::{
    AddrInfoFlags, AddrInfoHints, Channel, FdEventFlags, FdEvents, Flags, Options, ProcessFlags,
};

use xiao_runtime::component_support::values::Result;

use super::Error;
use super::host::{Interest, Wait};
use super::limits::{SOCKET_LIMIT, Sockets, dns_slot};
use super::protocol::Target;
use crate::http::budget::Budget;

/// 去重前允许的 DNS 地址记录数。
const MAX_RECORDS: usize = 16;
/// 解析阶段的绝对时长上限。
const DNS_TIME: Duration = Duration::from_secs(2);

/// 当次解析经归一、去重和地址策略通过的数值地址快照。
pub(super) struct Addresses {
    items: [IpAddr; MAX_RECORDS],
    len: usize,
}

impl Addresses {
    /// 对数值字面量执行相同的地址策略，跳过 resolver。
    pub(super) fn literal(ip: IpAddr) -> xiao_runtime::RuntimeResult<Self> {
        Self::from_records(&[ip])
    }

    /// 先核对记录计数，再校验整个地址集合。
    fn from_records(records: &[IpAddr]) -> xiao_runtime::RuntimeResult<Self> {
        if records.len() > MAX_RECORDS {
            return Err(Error::Limit.into());
        }
        let mut addresses = Self {
            items: [Ipv4Addr::UNSPECIFIED.into(); MAX_RECORDS],
            len: 0,
        };
        for &ip in records {
            let ip = ip.to_canonical();
            if ip.is_unspecified()
                || ip.is_multicast()
                || match ip {
                    IpAddr::V4(ip) => ip.is_broadcast(),
                    IpAddr::V6(ip) => ip.is_unicast_link_local(),
                }
            {
                return Err(Error::TargetDenied.into());
            }
            if !addresses.as_slice().contains(&ip) {
                addresses.items[addresses.len] = ip;
                addresses.len += 1;
            }
        }
        if addresses.len == 0 {
            return Err(Error::Dns.into());
        }
        Ok(addresses)
    }

    /// 借读固定大小结果中的实际地址前缀。
    pub(super) fn as_slice(&self) -> &[IpAddr] {
        &self.items[..self.len]
    }
}

/// 以固定容量保存 c-ares 回调公布的实时读写兴趣。
struct Interests {
    items: [Interest; SOCKET_LIMIT],
    len: usize,
    overflow: bool,
}

impl Interests {
    /// 按 c-ares 登记和退订通知更新描述符。
    fn update(&mut self, interest: Interest, active: bool) {
        let slot = self.items[..self.len]
            .iter()
            .position(|item| item.socket() == interest.socket());
        match (slot, active) {
            (Some(index), true) => self.items[index] = interest,
            (Some(index), false) => {
                self.len -= 1;
                self.items[index] = self.items[self.len];
            }
            (None, true) if self.len < self.items.len() => {
                self.items[self.len] = interest;
                self.len += 1;
            }
            (None, true) => self.overflow = true,
            (None, false) => {}
        }
    }
}

/// 建立无搜索后缀或查询缓存的同步 channel，结束时销毁。
pub(super) fn resolve<C>(
    target: &Target<'_>,
    wait: &Wait,
    budget: &mut Budget<'_, C>,
    #[cfg(test)] server: Option<SocketAddr>,
) -> Result<Addresses, C> {
    #[cfg(feature = "b8-evidence")]
    if target.origin.scheme.tls() && super::super::fixture::local_name(target.origin.host.as_str())
    {
        budget.check()?;
        return Ok(Addresses::literal(Ipv4Addr::LOCALHOST.into())?);
    }
    budget.phase(DNS_TIME, false)?;
    let _query = dns_slot()?;
    let interests = Arc::new(Mutex::new(Interests {
        items: [Interest::EMPTY; SOCKET_LIMIT],
        len: 0,
        overflow: false,
    }));
    let observed = Arc::clone(&interests);
    let mut options = Options::new();
    options
        .set_flags(Flags::NOSEARCH | Flags::NOALIASES)
        .set_timeout(DNS_TIME)
        .set_tries(1)
        .set_query_cache_max_ttl(0)
        .set_sock_send_buffer_size(65_536)
        .set_sock_receive_buffer_size(65_536)
        .set_udp_max_queries(None)
        .set_socket_state_callback(move |fd, read, write| {
            #[cfg(test)]
            if read || write {
                super::tests::remember_resolver_socket(fd);
            }
            observed
                .lock()
                .expect("DNS 等待表")
                .update(Interest::new(fd, read, write), read || write);
        });
    options.set_lookups("b").map_err(|_| Error::Internal)?;
    budget.check()?;
    #[cfg(test)]
    super::tests::observe(super::tests::Event::Resolver);
    let mut channel = budget.result(
        Channel::with_options(options)
            .map_err(map_dns)
            .map_err(Into::into),
    )?;
    #[cfg(test)]
    if let Some(server) = server {
        channel.set_servers([server.to_string()]).map_err(map_dns)?;
    }

    // 每个配置的 nameserver 最多一个 UDP 和一个 TCP，关闭 UDP 查询数轮换。
    let sockets = budget
        .result(Sockets::reserve(channel.servers().len().saturating_mul(2)).map_err(Into::into))?;
    let names = target.origin.host;
    let mut name = [0; 254];
    let hints = AddrInfoHints {
        flags: AddrInfoFlags::NOSORT | AddrInfoFlags::NUMERICSERV,
        ..Default::default()
    };
    let result = Arc::new(Mutex::new(None));
    let answer = Arc::clone(&result);
    channel.get_addrinfo(names.absolute_name(&mut name), None, &hints, move |items| {
        #[cfg(test)]
        if matches!(items, Err(c_ares::Error::ECANCELLED)) {
            super::tests::observe(super::tests::Event::DnsCancelled);
        }
        *answer.lock().expect("DNS 结果槽") = Some(items.map_err(map_dns).and_then(|items| {
            let mut records = [Ipv4Addr::UNSPECIFIED.into(); MAX_RECORDS + 1];
            let mut count = 0;
            for (slot, node) in records.iter_mut().zip(items.nodes()) {
                *slot = node.socket_addr().ok_or(Error::Dns)?.ip();
                count += 1;
            }
            Addresses::from_records(&records[..count])
        }));
    });
    let resolved = (|| {
        loop {
            budget.check()?;
            if let Some(result) = result.lock().expect("DNS 结果槽").take() {
                return budget.result(result.map_err(Into::into));
            }
            let (mut fds, len) = {
                let state = interests.lock().expect("DNS 等待表");
                if state.overflow || state.len > sockets.count() {
                    return Err(Error::Internal.into());
                }
                (state.items, state.len)
            };
            let timeout = channel.timeout(None).unwrap_or(DNS_TIME);
            wait.poll(&mut fds[..len], timeout, budget)?;
            let mut events: [FdEvents; SOCKET_LIMIT] =
                std::array::from_fn(|_| FdEvents::new(c_ares::SOCKET_BAD, FdEventFlags::empty()));
            let mut ready = 0;
            for fd in &fds[..len] {
                let (read, write) = fd.readiness();
                if read || write {
                    let mut flags = FdEventFlags::empty();
                    flags.set(FdEventFlags::READ, read);
                    flags.set(FdEventFlags::WRITE, write);
                    events[ready] = FdEvents::new(fd.socket(), flags);
                    ready += 1;
                }
            }
            let progressed = channel.process_fds(&events[..ready], ProcessFlags::empty());
            budget.result(progressed.map_err(map_dns).map_err(Into::into))?;
        }
    })();
    if resolved.is_err() {
        channel.cancel();
    }
    drop(channel);
    drop(sockets);
    budget.result(resolved)
}

/// 只交付已知 DNS 失败类别和分配错误。
fn map_dns(error: c_ares::Error) -> xiao_runtime::RuntimeError {
    match error {
        c_ares::Error::ETIMEOUT => Error::Timeout.into(),
        c_ares::Error::ENOMEM => super::allocation_error(),
        _ => Error::Dns.into(),
    }
}
